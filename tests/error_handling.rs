use std::error::Error;
use std::io;

use cairo::{Format, ImageSurface};
use snipdraft::capture::CaptureError;
use snipdraft::error::AppError;
use snipdraft::model::geometry::{GeometryError, IntRect};
use snipdraft::render::{RenderError, crop_surface};
use snipdraft::session::SessionError;
use snipdraft::storage::StorageError;

#[test]
fn cancelled_error_has_exit_code_2_and_is_not_shown() {
    let error = AppError::Cancelled;
    assert_eq!(error.exit_code(), 2);
    assert!(!error.shows_error());
    assert_eq!(error.to_string(), "cancelled");
}

#[test]
fn capture_cancellation_maps_to_app_cancellation() {
    let error = AppError::from(CaptureError::Cancelled);
    assert!(matches!(error, AppError::Cancelled));
    assert_eq!(error.exit_code(), 2);
    assert!(!error.shows_error());
}

#[test]
fn capture_failure_preserves_typed_source_and_exit_code_3() {
    let error = AppError::from(CaptureError::X11("display gone".to_string()));
    assert_eq!(error.exit_code(), 3);
    assert!(error.shows_error());
    assert!(
        error
            .to_string()
            .contains("X11 capture failed: display gone")
    );
    let source = error.source().expect("capture source must be retained");
    assert!(
        source
            .to_string()
            .contains("X11 capture failed: display gone")
    );
    assert!(source.downcast_ref::<CaptureError>().is_some());
}

#[test]
fn storage_error_preserves_source_chain_and_message() {
    let error = AppError::from(StorageError::Io(io::Error::new(
        io::ErrorKind::PermissionDenied,
        "synthetic write failure",
    )));
    assert_eq!(error.exit_code(), 1);
    assert!(error.shows_error());
    assert!(
        error
            .to_string()
            .contains("Could not save the capture. No screenshot file was created.")
    );
    let source = error.source().expect("storage source must be retained");
    assert!(source.downcast_ref::<StorageError>().is_some());
    assert!(
        source.source().is_some(),
        "io error must remain a nested cause"
    );
}

#[test]
fn render_error_wraps_geometry_source_and_converts_to_app_error() {
    let surface = ImageSurface::create(Format::ARgb32, 4, 4).unwrap();
    let error = crop_surface(&surface, IntRect::new(3, 3, 2, 2).unwrap()).unwrap_err();
    assert!(matches!(
        error,
        RenderError::Geometry(GeometryError::OutOfBounds)
    ));
    assert!(
        error.source().is_some(),
        "crop error must retain geometry cause"
    );

    let app = AppError::from(error);
    assert_eq!(app.exit_code(), 1);
    assert!(
        app.to_string()
            .contains("rectangle must be inside the image")
    );
    assert!(app.source().is_some());
}

#[test]
fn session_and_clipboard_errors_have_typed_sources_and_codes() {
    let session = AppError::from(SessionError::NoDisplay);
    assert_eq!(session.exit_code(), 3);
    assert!(session.shows_error());
    assert!(session.to_string().contains("no graphical display"));
    assert!(session.source().is_some());

    let display = AppError::NoDisplay;
    assert_eq!(display.exit_code(), 1);
    assert!(display.shows_error());
}

#[test]
fn usage_error_exits_1_and_is_shown() {
    let error = AppError::Usage("bad option".to_string());
    assert_eq!(error.exit_code(), 1);
    assert!(error.shows_error());
    assert!(error.to_string().contains("bad option"));
}
