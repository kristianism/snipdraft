//! X11 root-window capture and BGRX-to-Cairo pixel conversion.

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt, ImageFormat};

use crate::capture::CaptureError;

// X11 BGRX/ARGB32 format constants and Cairo buffer layout.
const BYTES_PER_PIXEL: usize = 4;
const X11_DEPTH_24: u8 = 24;
const X11_DEPTH_32: u8 = 32;
const X11_BITS_PER_PIXEL: u8 = 32;
const OPAQUE_ALPHA: u8 = u8::MAX;

/// Converts an X11 BGRX pixel buffer into Cairo-compatible ARGB32 bytes.
///
/// # Errors
///
/// Returns [`CaptureError::InvalidDimensions`] for zero or overflowing
/// dimensions, [`CaptureError::UnsupportedFormat`] for unsupported depth or
/// bits per pixel, and [`CaptureError::Image`] for a truncated source buffer or
/// Cairo stride failure.
pub fn convert_bgrx_to_argb(
    data: &[u8],
    width: u32,
    height: u32,
    depth: u8,
    bits_per_pixel: u8,
) -> Result<Vec<u8>, CaptureError> {
    if width == 0 || height == 0 {
        return Err(CaptureError::InvalidDimensions { width, height });
    }
    if !(depth == X11_DEPTH_24 || depth == X11_DEPTH_32) || bits_per_pixel != X11_BITS_PER_PIXEL {
        return Err(CaptureError::UnsupportedFormat {
            depth,
            bits_per_pixel,
        });
    }
    let pixel_count = width
        .checked_mul(height)
        .ok_or(CaptureError::InvalidDimensions { width, height })?;
    let expected_source_len = usize::try_from(pixel_count)
        .map_err(|_| CaptureError::InvalidDimensions { width, height })?
        .checked_mul(BYTES_PER_PIXEL)
        .ok_or(CaptureError::InvalidDimensions { width, height })?;
    if data.len() < expected_source_len {
        return Err(CaptureError::Image(format!(
            "X11 image buffer is too short: expected {expected_source_len} bytes, got {}",
            data.len()
        )));
    }

    let cairo_height =
        i32::try_from(height).map_err(|_| CaptureError::InvalidDimensions { width, height })?;
    let cairo_stride = usize::try_from(
        cairo::Format::ARgb32
            .stride_for_width(width)
            .map_err(|error| CaptureError::Image(error.to_string()))?,
    )
    .map_err(|error| CaptureError::Image(error.to_string()))?;
    let cairo_height_usize =
        usize::try_from(cairo_height).map_err(|error| CaptureError::Image(error.to_string()))?;
    let output_len = cairo_stride
        .checked_mul(cairo_height_usize)
        .ok_or(CaptureError::InvalidDimensions { width, height })?;
    let mut output = vec![0_u8; output_len];
    let width_usize =
        usize::try_from(width).map_err(|_| CaptureError::InvalidDimensions { width, height })?;
    let height_usize =
        usize::try_from(height).map_err(|_| CaptureError::InvalidDimensions { width, height })?;
    let source_stride = width_usize
        .checked_mul(BYTES_PER_PIXEL)
        .ok_or(CaptureError::InvalidDimensions { width, height })?;

    for y in 0..height_usize {
        for x in 0..width_usize {
            let src = y * source_stride + x * BYTES_PER_PIXEL;
            let dst = y * cairo_stride + x * BYTES_PER_PIXEL;
            output[dst] = data[src];
            output[dst + 1] = data[src + 1];
            output[dst + 2] = data[src + 2];
            output[dst + 3] = if depth == X11_DEPTH_24 {
                OPAQUE_ALPHA
            } else {
                data[src + 3]
            };
        }
    }
    Ok(output)
}

/// Captures the full X11 root window as an opaque ARGB32 Cairo surface.
///
/// # Errors
///
/// Returns a [`CaptureError::X11`] error if the X11 connection or image request
/// fails, or another [`CaptureError`] if the pixel format or dimensions are
/// invalid.
pub fn capture_root() -> Result<cairo::ImageSurface, CaptureError> {
    let (connection, screen_number) =
        x11rb::connect(None).map_err(|error| CaptureError::X11(error.to_string()))?;
    let setup = connection.setup();
    let screen = setup
        .roots
        .get(screen_number)
        .ok_or_else(|| CaptureError::X11(format!("invalid screen number {screen_number}")))?;
    let root = screen.root;
    let geometry = connection
        .get_geometry(root)
        .map_err(|error| CaptureError::X11(error.to_string()))?
        .reply()
        .map_err(|error| CaptureError::X11(error.to_string()))?;
    let image = connection
        .get_image(
            ImageFormat::Z_PIXMAP,
            root,
            geometry.x,
            geometry.y,
            geometry.width,
            geometry.height,
            u32::MAX,
        )
        .map_err(|error| CaptureError::X11(error.to_string()))?
        .reply()
        .map_err(|error| CaptureError::X11(error.to_string()))?;

    let width = u32::from(geometry.width);
    let height = u32::from(geometry.height);
    let bits_per_pixel = setup
        .pixmap_formats
        .iter()
        .find(|format| format.depth == image.depth)
        .map(|format| format.bits_per_pixel)
        .ok_or(CaptureError::UnsupportedFormat {
            depth: image.depth,
            bits_per_pixel: 0,
        })?;
    let pixels = convert_bgrx_to_argb(&image.data, width, height, image.depth, bits_per_pixel)?;
    let stride = cairo::Format::ARgb32
        .stride_for_width(width)
        .map_err(|error| CaptureError::Image(error.to_string()))?;
    let cairo_width =
        i32::try_from(width).map_err(|_| CaptureError::InvalidDimensions { width, height })?;
    let cairo_height =
        i32::try_from(height).map_err(|_| CaptureError::InvalidDimensions { width, height })?;
    cairo::ImageSurface::create_for_data(
        pixels,
        cairo::Format::ARgb32,
        cairo_width,
        cairo_height,
        stride,
    )
    .map_err(|error| CaptureError::Image(error.to_string()))
}
