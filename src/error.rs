//! Application error type and CLI exit-code mapping.
//!
//! Subsystem errors are retained as typed sources and propagated with `From`
//! conversions. Cancellation is the only error hidden from CLI diagnostics and
//! maps to exit code 2; capture and session failures map to exit code 3.

use thiserror::Error;

use crate::capture::CaptureError;
use crate::render::RenderError;
use crate::session::SessionError;
use crate::storage::StorageError;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    Usage(String),
    #[error("cancelled")]
    Cancelled,
    #[error("{0}")]
    Capture(#[source] CaptureError),
    #[error("{0}")]
    Session(#[from] SessionError),
    #[error("Could not save the capture. No screenshot file was created. {0}")]
    Storage(#[from] StorageError),
    #[error("{0}")]
    Render(#[from] RenderError),
    #[error("clipboard image conversion failed: {0}")]
    Clipboard(#[from] gtk4::glib::Error),
    #[error("no display is available")]
    NoDisplay,
}

impl From<CaptureError> for AppError {
    fn from(error: CaptureError) -> Self {
        match error {
            CaptureError::Cancelled => Self::Cancelled,
            other => Self::Capture(other),
        }
    }
}

impl AppError {
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Cancelled => 2,
            Self::Capture(_) | Self::Session(_) => 3,
            Self::Usage(_)
            | Self::Storage(_)
            | Self::Render(_)
            | Self::Clipboard(_)
            | Self::NoDisplay => 1,
        }
    }

    pub fn shows_error(&self) -> bool {
        !matches!(self, Self::Cancelled)
    }
}
