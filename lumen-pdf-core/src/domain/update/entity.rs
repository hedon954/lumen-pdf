use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AppUpdateOffer {
    pub version: String,
    pub notes: String,
    pub download_url: String,
    pub sha256: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum AppUpdateFailure {
    UnparseableCurrentVersion,
    FeedUnavailable,
    NoStableRelease,
    MissingDiskImage,
    MissingChecksum,
    UntrustedAssetUrl,
    ChecksumUnavailable,
    InvalidChecksum,
    RateLimited,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum AppUpdateStatus {
    UpToDate,
    Available {
        offer: AppUpdateOffer,
    },
    Failed {
        reason: AppUpdateFailure,
        detail: String,
    },
}

#[derive(Debug, Error, uniffi::Error)]
pub enum UpdateDownloadError {
    #[error("更新地址不受信任")]
    UntrustedUrl,
    #[error("已取消更新")]
    Cancelled,
    #[error("安装包校验失败")]
    ChecksumMismatch,
    #[error("{detail}")]
    Failed { detail: String },
}
