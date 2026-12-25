//! XDG desktop portal interactive screenshot capture.

use ashpd::desktop::ResponseError;
use ashpd::desktop::screenshot::Screenshot;

use crate::capture::CaptureError;

pub async fn capture_interactive() -> Result<cairo::ImageSurface, CaptureError> {
    let response = Screenshot::request()
        .interactive(true)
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
    let mut file =
        std::fs::File::open(&path).map_err(|error| CaptureError::Image(error.to_string()))?;
    cairo::ImageSurface::create_from_png(&mut file)
        .map_err(|error| CaptureError::Image(error.to_string()))
}

fn map_portal_error(error: ashpd::Error) -> CaptureError {
    match error {
        ashpd::Error::Response(ResponseError::Cancelled) => CaptureError::Cancelled,
        other => CaptureError::Portal(other.to_string()),
    }
}
