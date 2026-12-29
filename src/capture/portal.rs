//! XDG desktop portal full-screen screenshot capture.

use std::path::Path;
use std::time::Duration;

use ashpd::desktop::ResponseError;
use ashpd::desktop::screenshot::Screenshot;

use crate::capture::CaptureError;

/// Requests a non-interactive full-screen screenshot through the portal and
/// decodes it into a Cairo surface.
///
/// # Errors
///
/// Returns [`CaptureError::Cancelled`] when the portal denies or cancels the
/// request, [`CaptureError::InvalidPortalUri`] for a non-local URI, or
/// [`CaptureError::Portal`]/[`CaptureError::Image`] for call or decode failures.
pub async fn capture_screen() -> Result<cairo::ImageSurface, CaptureError> {
    let response = Screenshot::request()
        .interactive(false)
        .modal(true)
        .send()
        .await
        .map_err(map_portal_error)?
        .response()
        .map_err(map_portal_error)?;
    let url =
        url::Url::parse(response.uri().as_str()).map_err(|_| CaptureError::InvalidPortalUri)?;
    let path = url
        .to_file_path()
        .map_err(|()| CaptureError::InvalidPortalUri)?;
    open_portal_screenshot(&path)
}

fn open_portal_screenshot(path: &Path) -> Result<cairo::ImageSurface, CaptureError> {
    let decoded = match std::fs::File::open(path) {
        Ok(mut file) => cairo::ImageSurface::create_from_png(&mut file)
            .map_err(|error| CaptureError::Image(error.to_string())),
        Err(error) => Err(CaptureError::Image(error.to_string())),
    };
    if should_cleanup_portal_file(path) && portal_file_is_recent(path) {
        let _ = std::fs::remove_file(path);
    }
    decoded
}

fn portal_file_is_recent(path: &Path) -> bool {
    let Ok(modified) = std::fs::metadata(path).and_then(|metadata| metadata.modified()) else {
        return false;
    };
    modified
        .elapsed()
        .is_ok_and(|age| age <= Duration::from_secs(30))
}

fn map_portal_error(error: ashpd::Error) -> CaptureError {
    match error {
        ashpd::Error::Response(ResponseError::Cancelled) => CaptureError::Cancelled,
        other => CaptureError::Portal(other.to_string()),
    }
}

fn should_cleanup_portal_file(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let in_snipdraft_folder = path
        .parent()
        .and_then(Path::file_name)
        .and_then(|name| name.to_str())
        .is_some_and(|parent| parent == "Snipdraft");
    !in_snipdraft_folder
        && name.starts_with("Screenshot from ")
        && path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("png"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portal_cleanup_only_removes_generated_screenshot_files() {
        assert!(should_cleanup_portal_file(Path::new(
            "/home/user/Pictures/Screenshot from 2026-12-28 23-00-00.png"
        )));
        assert!(should_cleanup_portal_file(Path::new(
            "/run/user/1000/doc/abc/Screenshot from 2026-12-28 23-00-00.png"
        )));
        assert!(!should_cleanup_portal_file(Path::new(
            "/home/user/Pictures/Snipdraft/Screenshot from note.png"
        )));
        assert!(!should_cleanup_portal_file(Path::new(
            "/home/user/Pictures/holiday.png"
        )));
        assert!(!should_cleanup_portal_file(Path::new(
            "/home/user/Pictures/Screenshot from note.jpg"
        )));
    }

    #[test]
    fn portal_cleanup_requires_a_recent_file() {
        let dir = tempfile::tempdir().unwrap();
        let fresh = dir.path().join("Screenshot from now.png");
        std::fs::write(&fresh, b"png").unwrap();
        assert!(portal_file_is_recent(&fresh));
        assert!(!portal_file_is_recent(&dir.path().join("missing.png")));
    }

    #[test]
    fn portal_decode_failure_still_removes_the_generated_source_file() {
        let dir = tempfile::tempdir().unwrap();
        let broken = dir.path().join("Screenshot from broken.png");
        std::fs::write(&broken, b"not a png").unwrap();
        let error = open_portal_screenshot(&broken).unwrap_err();
        assert!(matches!(error, CaptureError::Image(_)));
        assert!(
            !broken.exists(),
            "failed decode must not leave the portal PNG"
        );

        let user_file = dir.path().join("holiday.png");
        std::fs::write(&user_file, b"not a png").unwrap();
        let error = open_portal_screenshot(&user_file).unwrap_err();
        assert!(matches!(error, CaptureError::Image(_)));
        assert!(user_file.exists(), "unrelated files must not be removed");
    }
}
