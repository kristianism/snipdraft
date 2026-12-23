use snipdraft::model::geometry::{CanvasTransform, IntRect, MonitorMapping, Point};

#[test]
fn normalizing_a_reverse_drag_produces_a_positive_rect() {
    let rect = IntRect::from_drag(Point { x: 100.0, y: 80.0 }, Point { x: 20.0, y: 10.0 })
        .expect("reverse drag should normalize");
    assert_eq!(
        rect,
        IntRect {
            x: 20,
            y: 10,
            width: 80,
            height: 70
        }
    );
}

#[test]
fn zero_size_rejected() {
    assert!(IntRect::from_drag(Point { x: 1.0, y: 1.0 }, Point { x: 1.0, y: 1.0 }).is_err());
    assert!(IntRect::new(0, 0, 0, 1).is_err());
    assert!(IntRect::new(0, 0, 1, 0).is_err());
}

#[test]
fn extreme_drag_is_rejected_without_overflow() {
    let start = Point {
        x: f64::from(i32::MIN),
        y: 0.0,
    };
    let end = Point {
        x: f64::from(i32::MAX),
        y: 10.0,
    };
    assert!(IntRect::from_drag(start, end).is_err());
}

#[test]
fn rectangles_are_clamped_to_image_bounds_including_edges() {
    let clamped = IntRect::new(-10, -5, 50, 40)
        .expect("valid source rectangle")
        .clamp_inside(30, 25)
        .expect("rectangle intersects image");
    assert_eq!(
        clamped,
        IntRect {
            x: 0,
            y: 0,
            width: 30,
            height: 25
        }
    );
    assert_eq!(
        IntRect::new(29, 24, 1, 1)
            .unwrap()
            .clamp_inside(30, 25)
            .unwrap(),
        IntRect {
            x: 29,
            y: 24,
            width: 1,
            height: 1
        }
    );
    assert!(
        IntRect::new(30, 25, 1, 1)
            .unwrap()
            .clamp_inside(30, 25)
            .is_err()
    );
}

#[test]
fn fit_centers_a_wide_image_without_upscaling() {
    let transform = CanvasTransform::fit(2000.0, 500.0, 1000.0, 1000.0).unwrap();
    assert!((transform.scale - 0.5).abs() < 0.0001);
    assert!(transform.offset_x.abs() < 0.0001);
    assert!((transform.offset_y - 375.0).abs() < 0.0001);

    let small = CanvasTransform::fit(100.0, 100.0, 500.0, 500.0).unwrap();
    assert!((small.scale - 1.0).abs() < 0.0001);
}

#[test]
fn round_trip_coordinates_include_monitor_offset_and_scale() {
    let transform = CanvasTransform {
        scale: 2.0,
        offset_x: 1920.0,
        offset_y: 100.0,
    };
    let image_point = Point { x: 10.0, y: 20.0 };
    let widget = transform.image_to_widget(image_point).unwrap();
    assert_eq!(
        widget,
        Point {
            x: 1940.0,
            y: 140.0
        }
    );
    let back = transform.widget_to_image(widget).unwrap();
    assert!((back.x - image_point.x).abs() < 0.001);
    assert!((back.y - image_point.y).abs() < 0.001);
}

#[test]
fn second_monitor_drag_crops_root_pixels_with_monitor_origin() {
    let first = MonitorMapping::new(1920.0, 0.0, 1.0).unwrap();
    let point = first.local_to_root(Point { x: 10.0, y: 5.0 }).unwrap();
    assert_eq!(point, Point { x: 1930.0, y: 5.0 });

    let scaled = MonitorMapping::new(1920.0, 0.0, 2.0).unwrap();
    let point = scaled.local_to_root(Point { x: 10.0, y: 5.0 }).unwrap();
    assert_eq!(point, Point { x: 1940.0, y: 10.0 });
    assert!(MonitorMapping::new(0.0, 0.0, 0.0).is_err());
}

#[test]
fn transforms_reject_non_finite_and_invalid_dimensions() {
    assert!(CanvasTransform::fit(0.0, 100.0, 100.0, 100.0).is_err());
    assert!(CanvasTransform::fit(f64::NAN, 100.0, 100.0, 100.0).is_err());
    let transform = CanvasTransform::fit(100.0, 100.0, 100.0, 100.0).unwrap();
    assert!(
        transform
            .widget_to_image(Point {
                x: f64::NAN,
                y: 0.0
            })
            .is_err()
    );
}
