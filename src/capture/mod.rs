//! Local screenshot capture backends and capture result types.

pub(crate) mod portal;
pub mod x11;

use thiserror::Error;

use crate::session::SessionBackend;

/// Failures reported by capture backends and pixel conversion.
#[derive(Debug, Error)]
pub enum CaptureError {
    /// The user dismissed the selection or portal dialog.
    #[error("capture cancelled")]
    Cancelled,
    /// An X11 connection or root-capture request failed.
    #[error("X11 capture failed: {0}")]
    X11(String),
    /// The X11 root image used an unsupported pixel format.
    #[error("unsupported X11 image format: depth {depth}, bits_per_pixel {bits_per_pixel}")]
    UnsupportedFormat {
        /// Image depth reported by X11.
        depth: u8,
        /// Bits per pixel reported by X11.
        bits_per_pixel: u8,
    },
    /// The capture dimensions were zero or did not fit the Cairo surface.
    #[error("invalid capture dimensions: {width}x{height}")]
    InvalidDimensions {
        /// Requested capture width.
        width: u32,
        /// Requested capture height.
        height: u32,
    },
    /// The portal returned a URI that is not a local file.
    #[error("invalid portal URI")]
    InvalidPortalUri,
    /// The XDG desktop portal screenshot request failed.
    #[error("portal capture failed: {0}")]
    Portal(String),
    /// Image decoding or Cairo surface creation failed.
    #[error("image decode failed: {0}")]
    Image(String),
}

/// Origin of a captured image surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureOrigin {
    /// Captured from the X11 root window for the custom selection overlay.
    X11Selection,
    /// Captured through the interactive XDG desktop portal.
    PortalImage,
}

/// Captured image surface together with the backend that produced it.
#[derive(Debug)]
pub struct CaptureResult {
    /// Decoded ARGB32 surface for the captured image.
    pub surface: cairo::ImageSurface,
    /// Capture backend that produced `surface`.
    pub origin: CaptureOrigin,
}

/// Synchronous boundary for obtaining a captured screenshot region.
pub trait CapturePort {
    /// Returns one captured region or a capture error.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureError::Cancelled`] on user cancellation or a backend
    /// specific error when capture fails.
    fn capture_region(&self) -> Result<CaptureResult, CaptureError>;
}

pub(crate) fn capture_region(backend: SessionBackend) -> Result<CaptureResult, CaptureError> {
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
