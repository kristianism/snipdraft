use crate::capture::{CaptureError, CapturePort, CaptureResult, capture_region};
use crate::error::AppError;
use crate::session::{SystemEnvironment, detect_session};

impl From<CaptureError> for AppError {
    fn from(error: CaptureError) -> Self {
        match error {
            CaptureError::Cancelled => Self::Cancelled,
            other => Self::CaptureUnavailable(other.to_string()),
        }
    }
}

pub fn dispatch_capture<P, F>(port: &P, mut on_success: F) -> Result<CaptureResult, AppError>
where
    P: CapturePort,
    F: FnMut(&CaptureResult) -> Result<(), AppError>,
{
    let result = port.capture_region().map_err(AppError::from)?;
    on_success(&result)?;
    Ok(result)
}

pub fn capture_region_with_system_backend() -> Result<CaptureResult, AppError> {
    let backend = detect_session(&SystemEnvironment)
        .map_err(|error| AppError::CaptureUnavailable(error.to_string()))?;
    capture_region(backend).map_err(AppError::from)
}
