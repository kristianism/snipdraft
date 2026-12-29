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

fn channel(pixel: u32, shift: u32) -> u8 {
    u8::try_from((pixel >> shift) & 0xFF).expect("masked channel fits u8")
}

fn pixel(surface: &mut ImageSurface, x: i32, y: i32) -> (u8, u8, u8, u8) {
    surface.flush();
    let stride = usize::try_from(surface.stride()).expect("surface stride is non-negative");
    let mut value = None;
    surface
        .with_data(|data| {
            let offset = usize::try_from(y).expect("test y is non-negative") * stride
                + usize::try_from(x).expect("test x is non-negative") * 4;
            let pixel = u32::from_ne_bytes([
                data[offset],
                data[offset + 1],
                data[offset + 2],
                data[offset + 3],
            ]);
            value = Some((
                channel(pixel, 16),
                channel(pixel, 8),
                channel(pixel, 0),
                channel(pixel, 24),
            ));
        })
        .unwrap();
    value.unwrap()
}

#[test]
fn crop_returns_the_requested_pixels_not_the_source_origin() {
    let source = quadrant_surface();
    let mut cropped = crop_surface(&source, IntRect::new(2, 2, 2, 2).expect("valid crop")).unwrap();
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
    crop_surface(&source, IntRect::new(3, 3, 2, 2).expect("valid rectangle")).unwrap_err();
    IntRect::new(0, 0, 0, 0).unwrap_err();
}

fn solid_surface(width: i32, height: i32, color: (f64, f64, f64)) -> ImageSurface {
    let surface = ImageSurface::create(Format::ARgb32, width, height).unwrap();
    {
        let cr = Context::new(&surface).unwrap();
        cr.set_source_rgb(color.0, color.1, color.2);
        cr.paint().unwrap();
    };
    surface.flush();
    surface
}

#[test]
fn flatten_changes_only_pixels_inside_the_annotation_bounds() {
    let original = solid_surface(24, 24, (0.2, 0.4, 0.6));
    let annotations = vec![
        Annotation::stroke(
            vec![Point { x: 8.0, y: 12.0 }, Point { x: 16.0, y: 12.0 }],
            Color::RED,
            4.0,
        )
        .expect("valid stroke"),
    ];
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
fn flatten_preserves_each_annotations_own_color() {
    let mut original = solid_surface(72, 24, (0.1, 0.1, 0.1));
    let original_pixel = pixel(&mut original, 8, 6);
    let annotations = vec![
        Annotation::stroke(
            vec![Point { x: 4.0, y: 6.0 }, Point { x: 14.0, y: 6.0 }],
            Color::BLUE,
            4.0,
        )
        .expect("valid blue stroke"),
        Annotation::rectangle(
            IntRect::new(20, 4, 10, 8).expect("valid rectangle"),
            Color::GREEN,
            2.0,
        )
        .expect("valid green rectangle"),
        Annotation::arrow(
            Point { x: 34.0, y: 18.0 },
            Point { x: 58.0, y: 18.0 },
            Color::AMBER,
            3.0,
        )
        .expect("valid amber arrow"),
        Annotation::stroke(
            vec![Point { x: 4.0, y: 18.0 }, Point { x: 14.0, y: 18.0 }],
            Color::PURPLE,
            4.0,
        )
        .expect("valid purple stroke"),
    ];
    let mut flattened = render_document(&original, &annotations).unwrap();
    assert_eq!(pixel(&mut flattened, 8, 6), (31, 111, 235, 255));
    assert_eq!(pixel(&mut flattened, 20, 8), (30, 142, 79, 255));
    assert_eq!(pixel(&mut flattened, 44, 18), (184, 110, 0, 255));
    assert_eq!(pixel(&mut flattened, 8, 18), (154, 79, 208, 255));
    assert_eq!(pixel(&mut original, 8, 6), original_pixel);
}

#[test]
fn flatten_draws_ellipse_outline_without_filling_interior_or_corners() {
    let mut original = solid_surface(40, 24, (0.2, 0.4, 0.6));
    let background = pixel(&mut original, 20, 12);
    let ellipse = Annotation::ellipse(
        IntRect::new(8, 4, 24, 16).expect("valid ellipse bounds"),
        Color::GREEN,
        2.0,
    )
    .expect("valid ellipse");
    let mut flattened = render_document(&original, &[ellipse]).unwrap();
    assert_eq!(pixel(&mut flattened, 20, 12), background);
    assert_eq!(pixel(&mut flattened, 8, 4), background);
    for (x, y) in [(20, 4), (20, 19), (8, 12), (31, 12)] {
        let nearby = [
            pixel(&mut flattened, x, y),
            pixel(&mut flattened, x + 1, y),
            pixel(&mut flattened, x, y + 1),
            pixel(&mut flattened, x + 1, y + 1),
        ];
        assert!(
            nearby.iter().any(|pixel| *pixel != background),
            "ellipse outline must paint near ({x}, {y})"
        );
    }
}

#[test]
fn flatten_draws_straight_line_without_arrowhead() {
    let mut original = solid_surface(40, 24, (0.2, 0.4, 0.6));
    let background = pixel(&mut original, 20, 12);
    let line = Annotation::line(
        Point { x: 8.0, y: 12.0 },
        Point { x: 32.0, y: 12.0 },
        Color::BLUE,
        3.0,
    )
    .expect("valid line");
    let mut flattened = render_document(&original, &[line]).unwrap();
    assert_eq!(pixel(&mut flattened, 20, 12), (31, 111, 235, 255));
    for (x, y) in [(22, 6), (22, 18), (12, 6), (12, 18)] {
        assert_eq!(
            pixel(&mut flattened, x, y),
            background,
            "straight line must not paint arrowhead pixels at ({x}, {y})"
        );
    }
}

#[test]
fn flatten_renders_all_annotation_kinds_without_resizing() {
    let original = solid_surface(40, 40, (0.2, 0.4, 0.6));
    let annotations = vec![
        Annotation::stroke(
            vec![Point { x: 5.0, y: 5.0 }, Point { x: 15.0, y: 5.0 }],
            Color::RED,
            3.0,
        )
        .expect("valid stroke"),
        Annotation::rectangle(
            IntRect::new(15, 15, 10, 10).expect("valid rectangle"),
            Color::RED,
            2.0,
        )
        .expect("valid annotation rectangle"),
        Annotation::arrow(
            Point { x: 5.0, y: 30.0 },
            Point { x: 30.0, y: 30.0 },
            Color::RED,
            3.0,
        )
        .expect("valid arrow"),
        Annotation::line(
            Point { x: 5.0, y: 36.0 },
            Point { x: 30.0, y: 36.0 },
            Color::RED,
            3.0,
        )
        .expect("valid line"),
    ];
    let flattened = render_document(&original, &annotations).unwrap();
    assert_eq!((flattened.width(), flattened.height()), (40, 40));
    let mut flattened = flattened;
    let mut original = original;
    assert_ne!(pixel(&mut flattened, 10, 5), pixel(&mut original, 10, 5));
    assert_ne!(pixel(&mut flattened, 15, 20), pixel(&mut original, 15, 20));
    assert_ne!(pixel(&mut flattened, 20, 30), pixel(&mut original, 20, 30));
    assert_ne!(pixel(&mut flattened, 20, 36), pixel(&mut original, 20, 36));
}
