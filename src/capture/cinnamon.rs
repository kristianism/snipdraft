//! Cinnamon compositor screenshot capture over session D-Bus.
//!
//! Cinnamon exposes `org.cinnamon.Screenshot` from the `cinnamon` process
//! (`/usr/bin/cinnamon --replace`). Mint's own `cinnamon-screenshot` uses this
//! service instead of the XDG portal, so calls from an unsandboxed host app do
//! not prompt for portal permission. This path is Cinnamon-specific and is not
//! available inside the Flatpak sandbox.

use std::fs::File;
use std::path::{Path, PathBuf};

use ashpd::zbus::Connection;

use crate::capture::CaptureError;

const BUS_NAME: &str = "org.cinnamon.Screenshot";
const OBJECT_PATH: &str = "/org/cinnamon/Screenshot";
const INTERFACE: &str = "org.cinnamon.Screenshot";

/// Returns whether the Cinnamon compositor screenshot service owns its bus name.
pub async fn is_available() -> bool {
    let Ok(connection) = Connection::session().await else {
        return false;
    };
    let Ok(reply) = connection
        .call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "NameHasOwner",
            &(BUS_NAME,),
        )
        .await
    else {
        return false;
    };
    reply.body().deserialize::<bool>().unwrap_or(false)
}

/// Captures the full desktop through the Cinnamon compositor to a temporary PNG
/// and decodes it into a Cairo surface.
///
/// # Errors
///
/// Returns [`CaptureError::Cinnamon`] when the D-Bus call fails or the
/// compositor reports failure, or [`CaptureError::Image`] when the returned PNG
/// cannot be decoded.
pub async fn capture_screen() -> Result<cairo::ImageSurface, CaptureError> {
    let connection = Connection::session()
        .await
        .map_err(|error| CaptureError::Cinnamon(error.to_string()))?;
    let directory = tempfile::Builder::new()
        .prefix("snipdraft-cinnamon-")
        .tempdir()
        .map_err(|error| CaptureError::Cinnamon(error.to_string()))?;
    let request_path = directory.path().join("capture.png");
    let request_name = request_path
        .to_str()
        .ok_or_else(|| CaptureError::Cinnamon("temporary path is not UTF-8".to_string()))?;
    let reply = connection
        .call_method(
            Some(BUS_NAME),
            OBJECT_PATH,
            Some(INTERFACE),
            "Screenshot",
            &(false, request_name, false),
        )
        .await
        .map_err(|error| CaptureError::Cinnamon(error.to_string()))?;
    let (success, filename_used): (bool, String) = reply
        .body()
        .deserialize()
        .map_err(|error| CaptureError::Cinnamon(error.to_string()))?;
    if !success {
        return Err(CaptureError::Cinnamon(
            "compositor reported screenshot failure".to_string(),
        ));
    }
    let source_path = PathBuf::from(filename_used);
    let mut file =
        File::open(&source_path).map_err(|error| CaptureError::Image(error.to_string()))?;
    let surface = cairo::ImageSurface::create_from_png(&mut file)
        .map_err(|error| CaptureError::Image(error.to_string()))?;
    remove_unexpected_source_file(directory.path(), &request_path, &source_path);
    Ok(surface)
}

fn remove_unexpected_source_file(request_dir: &Path, request_path: &Path, source_path: &Path) {
    if source_path != request_path && source_path.parent() == Some(request_dir) {
        let _ = std::fs::remove_file(source_path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compositor_output_cleanup_is_confined_to_the_request_directory() {
        let dir = tempfile::tempdir().unwrap();
        let request_path = dir.path().join("capture.png");
        let sibling_path = dir.path().join("capture-other.png");
        let outside = tempfile::tempdir().unwrap();
        let outside_path = outside.path().join("capture.png");
        for path in [&request_path, &sibling_path, &outside_path] {
            std::fs::write(path, b"png").unwrap();
        }

        remove_unexpected_source_file(dir.path(), &request_path, &sibling_path);
        assert!(!sibling_path.exists());

        remove_unexpected_source_file(dir.path(), &request_path, &request_path);
        assert!(request_path.exists());

        remove_unexpected_source_file(dir.path(), &request_path, &outside_path);
        assert!(
            outside_path.exists(),
            "a D-Bus reply must not delete files outside the request directory"
        );
    }
}
