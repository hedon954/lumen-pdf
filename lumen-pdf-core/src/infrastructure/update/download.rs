//! 把官方磁盘映像写到调用方给出的路径。
//!
//! 代理选择和检查更新相同。有代理时先走代理；传输失败或摘要不符再直连一次。
//! 没开代理时只直连，不猜测端口。

use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use futures_util::StreamExt;
use reqwest::Client;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

use crate::domain::update::{
    download_failure_detail, download_routes, is_official_release_asset_url, DownloadAttempt,
    DownloadCancel, DownloadRoute, UpdateDownloadError,
};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const READ_TIMEOUT: Duration = Duration::from_secs(60);
const TOTAL_TIMEOUT: Duration = Duration::from_secs(30 * 60);

static CANCEL: Mutex<DownloadCancel> = Mutex::new(DownloadCancel::new());

pub fn begin_download() {
    with_cancel(|state| {
        state.begin();
    });
}

pub fn cancel_download() {
    with_cancel(DownloadCancel::cancel);
}

pub async fn download_release_asset(
    url: &str,
    file_name: &str,
    destination: &Path,
    expected_bytes: u64,
    expected_sha256: &str,
    on_progress: impl Fn(f64) + Send + Sync,
) -> Result<(), UpdateDownloadError> {
    if !is_official_release_asset_url(url, file_name) {
        return Err(UpdateDownloadError::UntrustedUrl);
    }
    let ticket = current_ticket();
    if is_cancelled(ticket) {
        return Err(UpdateDownloadError::Cancelled);
    }
    let parsed = reqwest::Url::parse(url).map_err(|_| UpdateDownloadError::UntrustedUrl)?;
    let proxy_configured = crate::infrastructure::net::proxy::proxy_for(&parsed).is_some();
    let mut progress = Progress::new(&on_progress);
    let mut route_failures = Vec::new();
    let mut checksum_failed = false;

    for route in download_routes(proxy_configured) {
        if is_cancelled(ticket) {
            discard(destination).await;
            return Err(UpdateDownloadError::Cancelled);
        }
        progress.reset();
        match download_once(
            *route,
            url,
            destination,
            expected_bytes,
            expected_sha256,
            ticket,
            &mut progress,
        )
        .await
        {
            Ok(()) => return Ok(()),
            Err(AttemptError::Cancelled) => {
                discard(destination).await;
                return Err(UpdateDownloadError::Cancelled);
            }
            Err(AttemptError::Terminal(detail)) => {
                discard(destination).await;
                return Err(UpdateDownloadError::Failed {
                    detail: download_failure_detail(&[DownloadAttempt {
                        route: *route,
                        detail,
                    }]),
                });
            }
            Err(AttemptError::Route(detail)) => {
                discard(destination).await;
                checksum_failed = false;
                route_failures.push(DownloadAttempt {
                    route: *route,
                    detail,
                });
            }
            Err(AttemptError::Checksum) => {
                discard(destination).await;
                checksum_failed = true;
            }
        }
    }

    if checksum_failed {
        return Err(UpdateDownloadError::ChecksumMismatch);
    }
    Err(UpdateDownloadError::Failed {
        detail: download_failure_detail(&route_failures),
    })
}

enum AttemptError {
    Cancelled,
    Terminal(String),
    Route(String),
    Checksum,
}

async fn download_once(
    route: DownloadRoute,
    url: &str,
    destination: &Path,
    expected_bytes: u64,
    expected_sha256: &str,
    ticket: u64,
    progress: &mut Progress<'_>,
) -> Result<(), AttemptError> {
    let client = route_client(route)?;
    let response = tokio::select! {
        biased;
        () = wait_until_cancelled(ticket) => return Err(AttemptError::Cancelled),
        result = client.get(url).header("Accept", "application/octet-stream").send() => {
            result.map_err(|error| AttemptError::Route(transport(&error)))?
        }
    };
    let status = response.status();
    if !status.is_success() {
        return Err(AttemptError::Route(format!("HTTP {}", status.as_u16())));
    }

    let total = response
        .content_length()
        .filter(|length| *length > 0)
        .unwrap_or(expected_bytes);
    let mut file = tokio::fs::File::create(destination)
        .await
        .map_err(write_error)?;
    let mut hasher = Sha256::new();
    let mut written = 0u64;
    let mut stream = response.bytes_stream();
    loop {
        let next = tokio::select! {
            biased;
            () = wait_until_cancelled(ticket) => return Err(AttemptError::Cancelled),
            chunk = stream.next() => chunk,
        };
        match next {
            None => break,
            Some(Err(error)) => return Err(AttemptError::Route(transport(&error))),
            Some(Ok(chunk)) => {
                file.write_all(&chunk).await.map_err(write_error)?;
                hasher.update(&chunk);
                written = written.saturating_add(chunk.len() as u64);
                progress.report(fraction(written, total));
            }
        }
    }
    file.flush().await.map_err(write_error)?;
    let actual = hex::encode(hasher.finalize());
    if !checksum_ok(&actual, expected_sha256) {
        return Err(AttemptError::Checksum);
    }
    progress.report(1.0);
    Ok(())
}

fn route_client(route: DownloadRoute) -> Result<Client, AttemptError> {
    let builder = Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .read_timeout(READ_TIMEOUT)
        .timeout(TOTAL_TIMEOUT)
        .user_agent("LumenPDF")
        .redirect(super::github::update_redirect_policy());
    let builder = match route {
        DownloadRoute::Proxied => crate::infrastructure::net::proxy::configure(builder),
        DownloadRoute::Direct => builder.no_proxy(),
    };
    builder
        .build()
        .map_err(|error| AttemptError::Route(error.to_string()))
}

fn checksum_ok(actual: &str, expected: &str) -> bool {
    let expected = expected.trim();
    expected.is_empty() || actual.eq_ignore_ascii_case(expected)
}

fn fraction(written: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        (written as f64 / total as f64).clamp(0.0, 1.0)
    }
}

fn transport(error: &reqwest::Error) -> String {
    super::github::transport_detail(error)
}

fn write_error(error: std::io::Error) -> AttemptError {
    AttemptError::Terminal(format!("无法写入安装包：{error}"))
}

async fn discard(path: &Path) {
    let _ = tokio::fs::remove_file(path).await;
}

async fn wait_until_cancelled(ticket: u64) {
    loop {
        if is_cancelled(ticket) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

struct Progress<'a> {
    on_progress: &'a (dyn Fn(f64) + Send + Sync),
    last_reported: f64,
}

impl<'a> Progress<'a> {
    fn new(on_progress: &'a (dyn Fn(f64) + Send + Sync)) -> Self {
        Self {
            on_progress,
            last_reported: -1.0,
        }
    }

    fn reset(&mut self) {
        self.last_reported = -1.0;
        self.report(0.0);
    }

    fn report(&mut self, fraction: f64) {
        let fraction = fraction.clamp(0.0, 1.0);
        if self.last_reported >= 0.0 && fraction < 1.0 && fraction - self.last_reported < 0.01 {
            return;
        }
        self.last_reported = fraction;
        (self.on_progress)(fraction);
    }
}

fn with_cancel(update: impl FnOnce(&mut DownloadCancel)) {
    let mut guard = CANCEL.lock().unwrap_or_else(|err| err.into_inner());
    update(&mut guard);
}

fn current_ticket() -> u64 {
    CANCEL
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .current()
}

fn is_cancelled(ticket: u64) -> bool {
    CANCEL
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .is_cancelled(ticket)
}
