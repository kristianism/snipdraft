use std::path::PathBuf;

use chrono::Local;

use crate::capture::{CaptureError, CapturePort, CaptureResult, capture_region};
use crate::error::AppError;
use crate::model::document::Document;
use crate::session::{SystemEnvironment, detect_session};
use crate::storage::{StorageError, default_screenshot_dir, save_png_atomic};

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

impl From<StorageError> for AppError {
    fn from(error: StorageError) -> Self {
        Self::Storage(format!(
            "Could not save the capture. No screenshot file was created. {error}"
        ))
    }
}

pub fn autosave_and_open_editor<S, O>(
    surface: cairo::ImageSurface,
    save: S,
    open_editor: O,
) -> Result<Document, AppError>
where
    S: FnOnce(&cairo::ImageSurface) -> Result<PathBuf, StorageError>,
    O: FnOnce(&Document),
{
    let path = save(&surface).map_err(AppError::from)?;
    let document = Document::new(surface, path);
    open_editor(&document);
    Ok(document)
}

pub fn capture_autosave_with_system_backend() -> Result<Document, AppError> {
    let result = capture_region_with_system_backend()?;
    let dir = default_screenshot_dir().map_err(AppError::from)?;
    autosave_and_open_editor(
        result.surface,
        |surface| save_png_atomic(surface, &dir, Local::now(), false),
        |_document| {},
    )
}
