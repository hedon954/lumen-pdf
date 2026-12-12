use super::checksum::{asset_sha256, checksum_name, disk_image_name, parse_checksum_body};
use super::entity::{AppUpdateFailure, AppUpdateOffer, AppUpdateStatus};
use super::feed::{ReleaseFeed, ReleaseFeedError, RemoteRelease};
use super::url::is_official_release_asset_url;
use super::version::AppVersion;

const NOTES_LIMIT: usize = 8_000;

pub struct UpdateDomainService<F> {
    feed: F,
}

impl<F: ReleaseFeed> UpdateDomainService<F> {
    pub fn new(feed: F) -> Self {
        Self { feed }
    }

    pub async fn check(&self, current_version: &str) -> AppUpdateStatus {
        let Some(current) = AppVersion::parse(current_version) else {
            return failed(AppUpdateFailure::UnparseableCurrentVersion);
        };
        let releases = match self.feed.list_releases().await {
            Ok(releases) => releases,
            Err(error) => return status_for_list(error),
        };
        let Some(release) = newest_stable(&releases) else {
            return failed(AppUpdateFailure::NoStableRelease);
        };
        if release.version <= current {
            return AppUpdateStatus::UpToDate;
        }

        let version = release.version.to_string();
        let image_name = disk_image_name(&version);
        let sum_name = checksum_name(&version);
        let Some(image) = release.asset_named(&image_name) else {
            return failed(AppUpdateFailure::MissingDiskImage);
        };
        if !is_official_release_asset_url(&image.download_url, &image_name) {
            return failed(AppUpdateFailure::UntrustedAssetUrl);
        }
        if let Some(digest) = image.digest.as_deref().and_then(asset_sha256) {
            return available(
                release,
                &version,
                &image.download_url,
                digest,
                image.size_bytes,
            );
        }

        let Some(checksum) = release.asset_named(&sum_name) else {
            return failed(AppUpdateFailure::MissingChecksum);
        };
        if !is_official_release_asset_url(&checksum.download_url, &sum_name) {
            return failed(AppUpdateFailure::UntrustedAssetUrl);
        }

        let body = match self.feed.read_checksum(&checksum.download_url).await {
            Ok(body) => body,
            Err(ReleaseFeedError::RateLimited(detail)) => {
                return AppUpdateStatus::Failed {
                    reason: AppUpdateFailure::RateLimited,
                    detail,
                };
            }
            Err(ReleaseFeedError::Unavailable(detail)) => {
                return AppUpdateStatus::Failed {
                    reason: AppUpdateFailure::ChecksumUnavailable,
                    detail,
                };
            }
            Err(ReleaseFeedError::NotFound) => {
                return failed(AppUpdateFailure::ChecksumUnavailable);
            }
        };
        let Some(digest) = parse_checksum_body(&body, &image_name) else {
            return failed(AppUpdateFailure::InvalidChecksum);
        };

        available(
            release,
            &version,
            &image.download_url,
            digest,
            image.size_bytes,
        )
    }
}

fn available(
    release: &RemoteRelease,
    version: &str,
    download_url: &str,
    sha256: String,
    size_bytes: u64,
) -> AppUpdateStatus {
    AppUpdateStatus::Available {
        offer: AppUpdateOffer {
            version: version.to_string(),
            notes: limit_notes(&release.notes),
            download_url: download_url.to_string(),
            sha256,
            size_bytes,
        },
    }
}

fn newest_stable(releases: &[RemoteRelease]) -> Option<&RemoteRelease> {
    releases
        .iter()
        .filter(|release| !release.draft && !release.prerelease)
        .max_by(|left, right| left.version.cmp(&right.version))
}

fn limit_notes(notes: &str) -> String {
    notes.trim().chars().take(NOTES_LIMIT).collect()
}

fn failed(reason: AppUpdateFailure) -> AppUpdateStatus {
    AppUpdateStatus::Failed {
        reason,
        detail: String::new(),
    }
}

fn status_for_list(error: ReleaseFeedError) -> AppUpdateStatus {
    match error {
        ReleaseFeedError::NotFound => failed(AppUpdateFailure::NoStableRelease),
        ReleaseFeedError::RateLimited(detail) => AppUpdateStatus::Failed {
            reason: AppUpdateFailure::RateLimited,
            detail,
        },
        ReleaseFeedError::Unavailable(detail) => AppUpdateStatus::Failed {
            reason: AppUpdateFailure::FeedUnavailable,
            detail,
        },
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Mutex;

    use super::super::feed::{ReleaseFeed, ReleaseFeedError, RemoteAsset, RemoteRelease};
    use super::super::version::AppVersion;
    use super::{AppUpdateFailure, AppUpdateStatus, UpdateDomainService, NOTES_LIMIT};

    struct FakeFeed {
        releases: Mutex<Result<Vec<RemoteRelease>, ReleaseFeedError>>,
        checksums: HashMap<String, Result<String, ReleaseFeedError>>,
    }

    #[async_trait::async_trait]
    impl ReleaseFeed for FakeFeed {
        async fn list_releases(&self) -> Result<Vec<RemoteRelease>, ReleaseFeedError> {
            self.releases.lock().expect("feed").clone()
        }

        async fn read_checksum(&self, url: &str) -> Result<String, ReleaseFeedError> {
            self.checksums
                .get(url)
                .cloned()
                .unwrap_or(Err(ReleaseFeedError::Unavailable(String::new())))
        }
    }

    fn version(raw: &str) -> AppVersion {
        AppVersion::parse(raw).expect("version")
    }

    fn asset(version: &str, name: &str, size: u64) -> RemoteAsset {
        RemoteAsset {
            name: name.to_string(),
            download_url: format!(
                "https://github.com/hedon954/lumen-pdf/releases/download/v{version}/{name}"
            ),
            size_bytes: size,
            digest: None,
        }
    }

    fn digest() -> String {
        "cd".repeat(32)
    }

    fn stable(version_text: &str, notes: &str) -> RemoteRelease {
        let image = format!("LumenPDF-{version_text}.dmg");
        let sum = format!("LumenPDF-{version_text}.dmg.sha256");
        RemoteRelease {
            version: version(version_text),
            draft: false,
            prerelease: false,
            notes: notes.to_string(),
            assets: vec![
                asset(version_text, &image, 4096),
                asset(version_text, &sum, 64),
            ],
        }
    }

    fn checksum_body(version_text: &str) -> String {
        format!("{digest}  LumenPDF-{version_text}.dmg", digest = digest())
    }

    fn feed_for(releases: Vec<RemoteRelease>) -> FakeFeed {
        let mut checksums = HashMap::new();
        for release in &releases {
            let version = release.version.to_string();
            let url = format!(
                "https://github.com/hedon954/lumen-pdf/releases/download/v{version}/LumenPDF-{version}.dmg.sha256"
            );
            checksums.insert(url, Ok(checksum_body(&version)));
        }
        FakeFeed {
            releases: Mutex::new(Ok(releases)),
            checksums,
        }
    }

    fn available_version(status: AppUpdateStatus) -> String {
        match status {
            AppUpdateStatus::Available { offer } => offer.version,
            other => panic!("expected an update offer, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn offers_the_newest_stable_release_with_checksum() {
        let service = UpdateDomainService::new(feed_for(vec![
            stable("1.0.34", "fix reading"),
            stable("1.0.35", "newer"),
        ]));

        let status = service.check("1.0.33").await;

        match status {
            AppUpdateStatus::Available { offer } => {
                assert_eq!(offer.version, "1.0.35");
                assert_eq!(offer.notes, "newer");
                assert_eq!(offer.sha256, digest());
                assert_eq!(offer.size_bytes, 4096);
                assert!(offer.download_url.ends_with("/LumenPDF-1.0.35.dmg"));
            }
            other => panic!("expected an update offer, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn image_digest_is_the_checksum_when_the_sidecar_cannot_be_read() {
        let mut release = stable("1.0.41", "notes");
        let image_digest = "ab".repeat(32);
        release.assets[0].digest = Some(format!("SHA256:{image_digest}"));
        release.assets.pop();
        let mut feed = feed_for(vec![release]);
        feed.checksums.clear();
        let service = UpdateDomainService::new(feed);

        match service.check("1.0.40").await {
            AppUpdateStatus::Available { offer } => {
                assert_eq!(offer.sha256, image_digest);
                assert!(offer.download_url.ends_with("/LumenPDF-1.0.41.dmg"));
            }
            other => panic!("expected an update offer, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn malformed_image_digest_falls_back_to_the_checksum_file() {
        let expected = digest();
        for raw in [
            format!("sha512:{}", "ab".repeat(32)),
            "ab".repeat(32),
            "sha256:abcd".to_string(),
        ] {
            let mut release = stable("1.0.34", "notes");
            release.assets[0].digest = Some(raw);
            let service = UpdateDomainService::new(feed_for(vec![release]));
            match service.check("1.0.33").await {
                AppUpdateStatus::Available { offer } => assert_eq!(offer.sha256, expected),
                other => panic!("expected the checksum file, got {other:?}"),
            }
        }
    }

    #[tokio::test]
    async fn checksum_file_digest_is_not_the_disk_image_digest() {
        let mut release = stable("1.0.34", "notes");
        release.assets[1].digest = Some(format!("sha256:{}", "ab".repeat(32)));
        let url = release.assets[1].download_url.clone();
        let mut feed = feed_for(vec![release]);
        feed.checksums
            .insert(url, Err(ReleaseFeedError::Unavailable("down".into())));
        let service = UpdateDomainService::new(feed);

        assert_eq!(
            service.check("1.0.33").await,
            AppUpdateStatus::Failed {
                reason: AppUpdateFailure::ChecksumUnavailable,
                detail: "down".to_string(),
            }
        );
    }

    #[tokio::test]
    async fn untrusted_image_url_rejects_a_present_digest() {
        let mut release = stable("1.0.34", "notes");
        release.assets[0].download_url = "https://example.invalid/LumenPDF-1.0.34.dmg".into();
        release.assets[0].digest = Some(format!("sha256:{}", digest()));
        let service = UpdateDomainService::new(feed_for(vec![release]));

        assert_eq!(
            service.check("1.0.33").await,
            AppUpdateStatus::Failed {
                reason: AppUpdateFailure::UntrustedAssetUrl,
                detail: String::new(),
            }
        );
    }

    #[tokio::test]
    async fn current_or_older_release_is_up_to_date() {
        let service = UpdateDomainService::new(feed_for(vec![stable("1.0.9", "old")]));
        assert_eq!(service.check("v1.0.10").await, AppUpdateStatus::UpToDate);
        assert_eq!(service.check("1.0.9").await, AppUpdateStatus::UpToDate);
    }

    #[tokio::test]
    async fn skips_drafts_and_prereleases() {
        let mut newer = stable("1.0.40", "draft");
        newer.draft = true;
        let mut preview = stable("1.0.39", "preview");
        preview.prerelease = true;
        let service =
            UpdateDomainService::new(feed_for(vec![newer, preview, stable("1.0.34", "stable")]));

        assert_eq!(available_version(service.check("1.0.33").await), "1.0.34");
    }

    #[tokio::test]
    async fn missing_image_or_checksum_fails_closed() {
        let mut image_only = stable("1.0.34", "notes");
        image_only.assets.pop();
        let image_service = UpdateDomainService::new(feed_for(vec![image_only]));
        assert_eq!(
            image_service.check("1.0.33").await,
            AppUpdateStatus::Failed {
                reason: AppUpdateFailure::MissingChecksum,
                detail: String::new(),
            }
        );

        let mut checksum_only = stable("1.0.34", "notes");
        checksum_only.assets.remove(0);
        let checksum_service = UpdateDomainService::new(feed_for(vec![checksum_only]));
        assert_eq!(
            checksum_service.check("1.0.33").await,
            AppUpdateStatus::Failed {
                reason: AppUpdateFailure::MissingDiskImage,
                detail: String::new(),
            }
        );
    }

    #[tokio::test]
    async fn untrusted_asset_url_is_rejected() {
        let mut release = stable("1.0.34", "notes");
        release.assets[0].download_url = "https://example.invalid/LumenPDF-1.0.34.dmg".into();
        let service = UpdateDomainService::new(feed_for(vec![release]));

        assert_eq!(
            service.check("1.0.33").await,
            AppUpdateStatus::Failed {
                reason: AppUpdateFailure::UntrustedAssetUrl,
                detail: String::new(),
            }
        );
    }

    #[tokio::test]
    async fn invalid_or_unavailable_checksum_fails() {
        let release = stable("1.0.34", "notes");
        let mut feed = feed_for(vec![release.clone()]);
        let url = release.assets[1].download_url.clone();
        feed.checksums.insert(url.clone(), Ok("nope".into()));
        let invalid = UpdateDomainService::new(feed);
        assert_eq!(
            invalid.check("1.0.33").await,
            AppUpdateStatus::Failed {
                reason: AppUpdateFailure::InvalidChecksum,
                detail: String::new(),
            }
        );

        let mut missing = feed_for(vec![release]);
        missing
            .checksums
            .insert(url, Err(ReleaseFeedError::Unavailable(String::new())));
        let unavailable = UpdateDomainService::new(missing);
        assert_eq!(
            unavailable.check("1.0.33").await,
            AppUpdateStatus::Failed {
                reason: AppUpdateFailure::ChecksumUnavailable,
                detail: String::new(),
            }
        );
    }

    #[tokio::test]
    async fn feed_and_version_errors_are_distinct() {
        let limited = UpdateDomainService::new(FakeFeed {
            releases: Mutex::new(Err(ReleaseFeedError::RateLimited(
                "HTTP 403: API rate limit exceeded".to_string(),
            ))),
            checksums: HashMap::new(),
        });
        assert_eq!(
            limited.check("1.0.33").await,
            AppUpdateStatus::Failed {
                reason: AppUpdateFailure::RateLimited,
                detail: "HTTP 403: API rate limit exceeded".to_string(),
            }
        );

        let unavailable = UpdateDomainService::new(FakeFeed {
            releases: Mutex::new(Err(ReleaseFeedError::Unavailable(String::new()))),
            checksums: HashMap::new(),
        });
        assert_eq!(
            unavailable.check("1.0.33").await,
            AppUpdateStatus::Failed {
                reason: AppUpdateFailure::FeedUnavailable,
                detail: String::new(),
            }
        );

        let empty = UpdateDomainService::new(feed_for(vec![]));
        assert_eq!(
            empty.check("1.0.33").await,
            AppUpdateStatus::Failed {
                reason: AppUpdateFailure::NoStableRelease,
                detail: String::new(),
            }
        );
        assert_eq!(
            empty.check("beta").await,
            AppUpdateStatus::Failed {
                reason: AppUpdateFailure::UnparseableCurrentVersion,
                detail: String::new(),
            }
        );
    }

    #[tokio::test]
    async fn notes_are_trimmed_and_capped() {
        let notes = format!("  {}\n", "字".repeat(NOTES_LIMIT + 20));
        let service = UpdateDomainService::new(feed_for(vec![stable("1.0.34", &notes)]));
        match service.check("1.0.33").await {
            AppUpdateStatus::Available { offer } => {
                assert_eq!(offer.notes.chars().count(), NOTES_LIMIT);
                assert!(!offer.notes.starts_with(' '));
            }
            other => panic!("expected an update offer, got {other:?}"),
        }
    }
}
