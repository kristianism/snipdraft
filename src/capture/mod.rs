pub mod portal;
pub mod x11;

use thiserror::Error;

use crate::session::SessionBackend;

#[derive(Debug, Error)]
pub enum CaptureError {
    #[error("capture cancelled")]
    Cancelled,
    #[error("X11 capture failed: {0}")]
    X11(String),
    #[error("unsupported X11 image format: depth {depth}, bits_per_pixel {bits_per_pixel}")]
    UnsupportedFormat { depth: u8, bits_per_pixel: u8 },
    #[error("invalid capture dimensions: {width}x{height}")]
    InvalidDimensions { width: u32, height: u32 },
    #[error("invalid portal URI")]
    InvalidPortalUri,
    #[error("portal capture failed: {0}")]
    Portal(String),
    #[error("image decode failed: {0}")]
    Image(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureOrigin {
    X11Selection,
    PortalImage,
}

pub struct CaptureResult {
    pub surface: cairo::ImageSurface,
    pub origin: CaptureOrigin,
}

pub trait CapturePort {
    fn capture_region(&self) -> Result<CaptureResult, CaptureError>;
}

pub fn capture_region(backend: SessionBackend) -> Result<CaptureResult, CaptureError> {
    match backend {
        SessionBackend::X11 => x11::capture_root().map(|surface| CaptureResult {
            surface,
            origin: CaptureOrigin::X11Selection,
        }),
        SessionBackend::Portal => {
            crate::runtime::block_on(portal::capture_interactive()).map(|surface| CaptureResult {
                surface,
                origin: CaptureOrigin::PortalImage,
            })
        }
    }
}
