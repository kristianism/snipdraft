use cairo::{Context, Format, ImageSurface};
use snipdraft::model::annotation::{Annotation, Color};
use snipdraft::model::geometry::{IntRect, Point};
use snipdraft::render::{crop_surface, render_document};

fn quadrant_surface() -> ImageSurface {
    let surface = ImageSurface::create(Format::ARgb32, 4, 4).unwrap();
    {
        let cr = Context::new(&surface).unwrap();
        let quadrants = [
            (0.0, 0.0, 1.0, 0.0, 0.0), // top-left red
            (2.0, 0.0, 0.0, 1.0, 0.0), // top-right green
            (0.0, 2.0, 0.0, 0.0, 1.0), // bottom-left blue
            (2.0, 2.0, 1.0, 1.0, 0.0), // bottom-right yellow
        ];
        for (x, y, r, g, b) in quadrants {
            cr.set_source_rgb(r, g, b);
            cr.rectangle(x, y, 2.0, 2.0);
            cr.fill().unwrap();
        }
    }
    surface.flush();
    surface
}

fn pixel(surface: &mut ImageSurface, x: i32, y: i32) -> (u8, u8, u8, u8) {
    surface.flush();
    let stride = surface.stride() as usize;
    let mut value = None;
    surface
        .with_data(|data| {
            let offset = y as usize * stride + x as usize * 4;
            let pixel = u32::from_ne_bytes([
                data[offset],
                data[offset + 1],
                data[offset + 2],
                data[offset + 3],
            ]);
            value = Some((
                (pixel >> 16) as u8,
                (pixel >> 8) as u8,
                pixel as u8,
                (pixel >> 24) as u8,
            ));
        })
        .unwrap();
    value.unwrap()
}

#[test]
fn crop_returns_the_requested_pixels_not_the_source_origin() {
    let source = quadrant_surface();
    let mut cropped = crop_surface(
        &source,
        IntRect {
            x: 2,
            y: 2,
            width: 2,
            height: 2,
        },
    )
    .unwrap();
    assert_eq!((cropped.width(), cropped.height()), (2, 2));
    for y in 0..2 {
        for x in 0..2 {
            assert_eq!(pixel(&mut cropped, x, y), (255, 255, 0, 255));
        }
    }
}

#[test]
fn crop_rejects_out_of_bounds_and_empty_rectangles() {
    let source = quadrant_surface();
    assert!(
        crop_surface(
            &source,
            IntRect {
                x: 3,
                y: 3,
                width: 2,
                height: 2
            }
        )
        .is_err()
    );
    assert!(
        crop_surface(
            &source,
            IntRect {
                x: 0,
                y: 0,
                width: 0,
                height: 0
            }
        )
        .is_err()
    );
}

fn solid_surface(width: i32, height: i32, color: (f64, f64, f64)) -> ImageSurface {
    let surface = ImageSurface::create(Format::ARgb32, width, height).unwrap();
    {
        let cr = Context::new(&surface).unwrap();
        cr.set_source_rgb(color.0, color.1, color.2);
        cr.paint().unwrap();
    }
    surface.flush();
    surface
}

#[test]
fn flatten_changes_only_pixels_inside_the_annotation_bounds() {
    let original = solid_surface(24, 24, (0.2, 0.4, 0.6));
    let annotations = vec![Annotation::Stroke {
        points: vec![Point { x: 8.0, y: 12.0 }, Point { x: 16.0, y: 12.0 }],
        color: Color::RED,
        width: 4.0,
    }];
    let mut flattened = render_document(&original, &annotations).unwrap();
    let mut unchanged_source = solid_surface(24, 24, (0.2, 0.4, 0.6));
    assert_eq!(
        pixel(&mut flattened, 12, 12),
        (217, 48, 37, 255),
        "annotation center must be painted"
    );
    for (x, y) in [(0, 0), (23, 0), (0, 23), (23, 23), (2, 12), (22, 12)] {
        assert_eq!(
            pixel(&mut flattened, x, y),
            pixel(&mut unchanged_source, x, y),
            "pixel outside annotation bounds must remain original"
        );
    }
}

#[test]
fn flatten_renders_all_annotation_kinds_without_resizing() {
    let original = solid_surface(40, 40, (0.2, 0.4, 0.6));
    let annotations = vec![
        Annotation::Stroke {
            points: vec![Point { x: 5.0, y: 5.0 }, Point { x: 15.0, y: 5.0 }],
            color: Color::RED,
            width: 3.0,
        },
        Annotation::Rectangle {
            rect: IntRect {
                x: 15,
                y: 15,
                width: 10,
                height: 10,
            },
            color: Color::RED,
            width: 2.0,
        },
        Annotation::Arrow {
            start: Point { x: 5.0, y: 30.0 },
            end: Point { x: 30.0, y: 30.0 },
            color: Color::RED,
            width: 3.0,
        },
    ];
    let flattened = render_document(&original, &annotations).unwrap();
    assert_eq!((flattened.width(), flattened.height()), (40, 40));
    let mut flattened = flattened;
    let mut original = original;
    assert_ne!(pixel(&mut flattened, 10, 5), pixel(&mut original, 10, 5));
    assert_ne!(pixel(&mut flattened, 15, 20), pixel(&mut original, 15, 20));
    assert_ne!(pixel(&mut flattened, 20, 30), pixel(&mut original, 20, 30));
}
