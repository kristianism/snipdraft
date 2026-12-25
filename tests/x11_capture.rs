use snipdraft::capture::x11::{capture_root, convert_bgrx_to_argb};

#[test]
fn bgrx_input_becomes_opaque_cairo_argb() {
    let output = convert_bgrx_to_argb(&[0x11, 0x22, 0x33, 0x00], 1, 1, 24, 32).unwrap();
    let pixel = u32::from_ne_bytes([output[0], output[1], output[2], output[3]]);
    assert_eq!(pixel, 0xFF33_2211);
    assert_eq!(output[3], 0xFF);
}

#[test]
fn invalid_pixel_format_is_rejected() {
    let error = convert_bgrx_to_argb(&[0; 4], 1, 1, 16, 16).unwrap_err();
    assert!(matches!(
        error,
        snipdraft::capture::CaptureError::UnsupportedFormat { .. }
    ));
}

#[test]
fn huge_dimensions_are_rejected_without_overflow() {
    let error = convert_bgrx_to_argb(&[], u32::MAX, u32::MAX, 24, 32).unwrap_err();
    assert!(matches!(
        error,
        snipdraft::capture::CaptureError::InvalidDimensions { .. }
    ));
}

#[test]
#[ignore = "requires an X server; run under xvfb-run"]
fn capture_root_has_expected_dimensions() {
    let surface = capture_root().expect("Xvfb root capture should succeed");
    assert_eq!((surface.width(), surface.height()), (800, 600));
    surface.flush();
    surface
        .with_data(|data| {
            assert_ne!(data, []);
            let (pixels, remainder) = data.as_chunks::<4>();
            assert!(
                remainder.is_empty(),
                "ARGB32 data must be four-byte aligned"
            );
            for pixel in pixels {
                assert_eq!(pixel[3], 255, "X11 root capture must be opaque");
            }
        })
        .unwrap();
}
