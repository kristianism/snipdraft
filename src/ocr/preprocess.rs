//! Local image preparation before Tesseract OCR.
//!
//! Screenshots often mix dark UI chrome with light cards containing small,
//! low-contrast text. Global contrast stretching cannot help both regions at
//! once, so each tile of the image is stretched independently. Low-range
//! tiles are left as grayscale to avoid amplifying flat background noise.

use cairo::{Context, Format, ImageSurface};

use crate::ocr::OcrError;

/// Width and height of one local contrast-normalization tile in pixels.
pub const OCR_NORMALIZATION_TILE: u32 = 64;

/// Minimum luminance range required before a tile is contrast-stretched.
const MIN_TILE_RANGE: u8 = 12;

const LUMINANCE_RED: u32 = 299;
const LUMINANCE_GREEN: u32 = 587;
const LUMINANCE_BLUE: u32 = 114;

fn luminance(data: &[u8], offset: usize) -> Option<u8> {
    let blue = u32::from(data.get(offset).copied()?);
    let green = u32::from(data.get(offset + 1).copied()?);
    let red = u32::from(data.get(offset + 2).copied()?);
    let value = (LUMINANCE_RED * red + LUMINANCE_GREEN * green + LUMINANCE_BLUE * blue) / 1000;
    u8::try_from(value).ok()
}

/// Normalizes luminance contrast independently in square tiles of `tile` pixels.
///
/// `data` is Cairo ARGB32 (`B`, `G`, `R`, `A` byte order on little-endian
/// targets) with `stride` bytes per row. Alpha bytes are preserved. Tiles
/// whose luminance range is below the 12-level minimum are converted to
/// grayscale without stretching.
pub fn normalize_luminance(data: &mut [u8], width: u32, height: u32, stride: usize, tile: u32) {
    let width = width as usize;
    let height = height as usize;
    let tile = tile as usize;
    if width == 0 || height == 0 || tile == 0 || stride < width * 4 {
        return;
    }
    for tile_y in (0..height).step_by(tile) {
        let y_end = (tile_y + tile).min(height);
        for tile_x in (0..width).step_by(tile) {
            let x_end = (tile_x + tile).min(width);
            let mut min_luma = u8::MAX;
            let mut max_luma = 0_u8;
            for y in tile_y..y_end {
                let row = y * stride;
                for x in tile_x..x_end {
                    if let Some(luma) = luminance(data, row + x * 4) {
                        min_luma = min_luma.min(luma);
                        max_luma = max_luma.max(luma);
                    }
                }
            }
            let range = max_luma.saturating_sub(min_luma);
            for y in tile_y..y_end {
                let row = y * stride;
                for x in tile_x..x_end {
                    let offset = row + x * 4;
                    let Some(luma) = luminance(data, offset) else {
                        continue;
                    };
                    let normalized = if range >= MIN_TILE_RANGE {
                        let stretched = (u32::from(luma - min_luma) * 255) / u32::from(range);
                        u8::try_from(stretched).unwrap_or(u8::MAX)
                    } else {
                        luma
                    };
                    data[offset] = normalized;
                    data[offset + 1] = normalized;
                    data[offset + 2] = normalized;
                }
            }
        }
    }
}

/// Decodes PNG bytes, applies local luminance normalization, and re-encodes PNG.
///
/// # Errors
///
/// Returns [`OcrError::Prepare`] when Cairo cannot decode the PNG, create the
/// working surface, access pixels, or encode the prepared PNG.
pub fn prepare_png_for_ocr(png: &[u8]) -> Result<Vec<u8>, OcrError> {
    let mut reader = png;
    let decoded = ImageSurface::create_from_png(&mut reader)
        .map_err(|error| OcrError::Prepare(error.to_string()))?;
    let width = u32::try_from(decoded.width())
        .map_err(|_| OcrError::Prepare("invalid OCR image width".to_string()))?;
    let height = u32::try_from(decoded.height())
        .map_err(|_| OcrError::Prepare("invalid OCR image height".to_string()))?;
    let mut surface = ImageSurface::create(Format::ARgb32, decoded.width(), decoded.height())
        .map_err(|error| OcrError::Prepare(error.to_string()))?;
    let context = Context::new(&surface).map_err(|error| OcrError::Prepare(error.to_string()))?;
    context
        .set_source_surface(&decoded, 0.0, 0.0)
        .map_err(|error| OcrError::Prepare(error.to_string()))?;
    context
        .paint()
        .map_err(|error| OcrError::Prepare(error.to_string()))?;
    drop(context);
    surface.flush();
    let stride = usize::try_from(surface.stride())
        .map_err(|_| OcrError::Prepare("invalid OCR image stride".to_string()))?;
    let mut data = surface
        .data()
        .map_err(|error| OcrError::Prepare(error.to_string()))?;
    normalize_luminance(&mut data, width, height, stride, OCR_NORMALIZATION_TILE);
    drop(data);
    let mut prepared = Vec::new();
    surface
        .write_to_png(&mut prepared)
        .map_err(|error| OcrError::Prepare(error.to_string()))?;
    Ok(prepared)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luminance_uses_argb_byte_order() {
        let data = [0_u8, 0, 255, 255];
        assert_eq!(luminance(&data, 0), Some(76));
    }

    #[test]
    fn short_input_is_safely_ignored() {
        let mut data = [10_u8; 3];
        normalize_luminance(&mut data, 2, 2, 8, 64);
        assert_eq!(data, [10_u8; 3]);
    }
}
