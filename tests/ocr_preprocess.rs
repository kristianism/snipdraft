use cairo::{Format, ImageSurface};
use snipdraft::ocr::preprocess::{normalize_luminance, prepare_png_for_ocr};

fn pixel(gray: u8) -> [u8; 4] {
    // ARGB32 on little-endian stores B, G, R, A.
    [gray, gray, gray, 255]
}

#[test]
fn normalize_luminance_stretches_tile_contrast_and_preserves_alpha() {
    let mut data = Vec::new();
    for gray in [100_u8, 150, 150, 100] {
        data.extend_from_slice(&pixel(gray));
    }
    normalize_luminance(&mut data, 2, 2, 8, 64);
    assert_eq!(&data[0..4], &[0, 0, 0, 255]);
    assert_eq!(&data[4..8], &[255, 255, 255, 255]);
}

#[test]
fn normalize_luminance_keeps_low_range_tiles_and_stride_padding_unchanged() {
    let width = 128_u32;
    let height = 1_u32;
    let stride = width as usize * 4;
    let mut data = vec![0_u8; stride * height as usize];
    for x in 0..width as usize {
        let gray = if x < 64 {
            if x % 2 == 0 { 100 } else { 150 }
        } else if x % 2 == 0 {
            20
        } else {
            25
        };
        data[x * 4..x * 4 + 4].copy_from_slice(&pixel(gray));
    }
    normalize_luminance(&mut data, width, height, stride, 64);
    assert_eq!(&data[0..4], &[0, 0, 0, 255]);
    assert_eq!(&data[4..8], &[255, 255, 255, 255]);
    assert_eq!(&data[64 * 4..64 * 4 + 4], &[20, 20, 20, 255]);
    assert_eq!(&data[65 * 4..65 * 4 + 4], &[25, 25, 25, 255]);
}

#[test]
fn prepare_png_for_ocr_normalizes_and_returns_a_valid_png() {
    let mut surface = ImageSurface::create(Format::ARgb32, 2, 2).unwrap();
    let mut data = surface.data().unwrap();
    data[0..4].copy_from_slice(&pixel(50));
    data[4..8].copy_from_slice(&pixel(200));
    data[8..12].copy_from_slice(&pixel(200));
    data[12..16].copy_from_slice(&pixel(50));
    drop(data);
    surface.flush();
    let mut png = Vec::new();
    surface.write_to_png(&mut png).unwrap();
    let prepared = prepare_png_for_ocr(&png).unwrap();
    let mut reader: &[u8] = &prepared;
    let decoded = ImageSurface::create_from_png(&mut reader).unwrap();
    assert_eq!((decoded.width(), decoded.height()), (2, 2));
    let mut pixels = Vec::new();
    decoded
        .with_data(|data| pixels.extend_from_slice(&data[0..16]))
        .unwrap();
    assert_eq!(&pixels[0..4], &[0, 0, 0, 255]);
    assert_eq!(&pixels[4..8], &[255, 255, 255, 255]);
}
