//! 安装包下载先走哪条路。没有网络访问。

const DETAIL_CHAR_LIMIT: usize = 400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadRoute {
    /// 使用这一刻为该地址选出的代理。
    Proxied,
    /// 忽略系统代理和环境变量。
    Direct,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadAttempt {
    pub route: DownloadRoute,
    pub detail: String,
}

/// 有代理时先走代理：用户打开代理，通常是因为直连到不了。
/// 没开代理时只直连，不猜测端口。
pub fn download_routes(proxy_configured: bool) -> &'static [DownloadRoute] {
    if proxy_configured {
        &[DownloadRoute::Proxied, DownloadRoute::Direct]
    } else {
        &[DownloadRoute::Direct]
    }
}

/// 面板上的传输原因。查询串会被去掉，两条路线都失败时标出各自的结果。
pub fn download_failure_detail(attempts: &[DownloadAttempt]) -> String {
    let text = match attempts {
        [] => return String::new(),
        [attempt] => redact_signed_query(&attempt.detail),
        many => many
            .iter()
            .map(|attempt| {
                let detail = redact_signed_query(&attempt.detail);
                let detail = if detail.trim().is_empty() {
                    "失败".to_string()
                } else {
                    detail
                };
                format!("{}：{detail}", attempt.route.label())
            })
            .collect::<Vec<_>>()
            .join(" "),
    };
    text.chars().take(DETAIL_CHAR_LIMIT).collect()
}

/// 丢掉 `?` 到空白或右括号之间的内容，避免签名参数出现在界面上。
pub fn redact_signed_query(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(character) = chars.next() {
        if character == '?' {
            for next in chars.by_ref() {
                if next.is_whitespace() || next == ')' {
                    out.push(next);
                    break;
                }
            }
        } else {
            out.push(character);
        }
    }
    out
}

impl DownloadRoute {
    fn label(self) -> &'static str {
        match self {
            Self::Proxied => "代理",
            Self::Direct => "直连",
        }
    }
}

/// 一次下载的取消范围。新的开始不会继承上一次的取消。
#[derive(Debug, Default)]
pub struct DownloadCancel {
    active: u64,
    cancelled: u64,
}

impl DownloadCancel {
    pub const fn new() -> Self {
        Self {
            active: 0,
            cancelled: 0,
        }
    }

    pub fn begin(&mut self) -> u64 {
        self.active = self.active.wrapping_add(1).max(1);
        self.active
    }

    pub fn cancel(&mut self) {
        if self.active != 0 {
            self.cancelled = self.active;
        }
    }

    pub fn current(&self) -> u64 {
        self.active
    }

    pub fn is_cancelled(&self, ticket: u64) -> bool {
        ticket != 0 && self.cancelled == ticket
    }
}

#[cfg(test)]
mod tests {
    use super::{
        download_failure_detail, download_routes, DownloadAttempt, DownloadCancel, DownloadRoute,
    };

    #[test]
    fn direct_only_when_no_proxy_is_configured() {
        assert_eq!(download_routes(false), &[DownloadRoute::Direct]);
    }

    #[test]
    fn proxy_is_tried_before_direct() {
        assert_eq!(
            download_routes(true),
            &[DownloadRoute::Proxied, DownloadRoute::Direct]
        );
    }

    #[test]
    fn one_failure_keeps_the_reason_without_a_route_label() {
        let detail = download_failure_detail(&[DownloadAttempt {
            route: DownloadRoute::Direct,
            detail: "timed out".to_string(),
        }]);
        assert_eq!(detail, "timed out");
    }

    #[test]
    fn both_failures_name_the_route_and_drop_the_signed_query() {
        let detail = download_failure_detail(&[
            DownloadAttempt {
                route: DownloadRoute::Proxied,
                detail: "error sending request for url (https://release-assets.githubusercontent.com/a?sig=secret)".to_string(),
            },
            DownloadAttempt {
                route: DownloadRoute::Direct,
                detail: "connection refused".to_string(),
            },
        ]);
        assert_eq!(
            detail,
            "代理：error sending request for url (https://release-assets.githubusercontent.com/a) 直连：connection refused"
        );
    }

    #[test]
    fn failure_detail_stays_within_the_character_limit() {
        let detail = download_failure_detail(&[DownloadAttempt {
            route: DownloadRoute::Direct,
            detail: "a".repeat(500),
        }]);
        assert_eq!(detail.chars().count(), 400);
    }

    #[test]
    fn cancel_applies_only_to_the_download_that_was_current() {
        let mut state = DownloadCancel::default();
        state.cancel();
        let first = state.begin();
        assert!(!state.is_cancelled(first));

        state.cancel();
        assert!(state.is_cancelled(first));
        assert_eq!(state.current(), first);

        let second = state.begin();
        assert!(state.is_cancelled(first));
        assert!(!state.is_cancelled(second));
    }
}
