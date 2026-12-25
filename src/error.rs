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

/// Top-level application failure with a typed source and CLI exit code.
#[derive(Debug, Error)]
pub enum AppError {
    /// Command-line usage error containing the rendered diagnostic.
    #[error("{0}")]
    Usage(String),
    /// Capture or dialog cancellation; no diagnostic is shown.
    #[error("cancelled")]
    Cancelled,
    /// Capture backend failure; cancellation is normalized to [`AppError::Cancelled`].
    #[error("{0}")]
    Capture(#[source] CaptureError),
    /// Session/backend detection failure.
    #[error("{0}")]
    Session(#[from] SessionError),
    /// Screenshot storage failure preserving the underlying storage error.
    #[error("Could not save the capture. No screenshot file was created. {0}")]
    Storage(#[from] StorageError),
    /// Rendering or PNG encoding failure preserving the render source.
    #[error("{0}")]
    Render(#[from] RenderError),
    /// GTK clipboard texture conversion failure.
    #[error("clipboard image conversion failed: {0}")]
    Clipboard(#[from] gtk4::glib::Error),
    /// No display was available for a clipboard operation.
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
    /// Returns the process exit code associated with this error.
    ///
    /// Cancellation is `2`, capture/session failures are `3`, and all other
    /// application errors are `1`.
    #[must_use]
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

    /// Returns whether the CLI should print this error to stderr.
    ///
    /// Cancellation is intentionally silent; every other variant is shown.
    #[must_use]
    pub fn shows_error(&self) -> bool {
        !matches!(self, Self::Cancelled)
    }
}
