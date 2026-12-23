use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    Usage(String),
    #[error("cancelled")]
    Cancelled,
    #[error("capture backend unavailable: {0}")]
    CaptureUnavailable(String),
    #[error("OCR unavailable or failed: {0}")]
    Ocr(String),
    #[error("{0}")]
    Storage(String),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl AppError {
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Cancelled => 2,
            Self::CaptureUnavailable(_) => 3,
            Self::Ocr(_) => 4,
            Self::Usage(_) | Self::Storage(_) | Self::Other(_) => 1,
        }
    }

    pub fn shows_error(&self) -> bool {
        !matches!(self, Self::Cancelled)
    }
}
