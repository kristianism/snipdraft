use cairo::{Context, Format, ImageSurface};
use snipdraft::model::geometry::IntRect;
use snipdraft::render::crop_surface;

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
