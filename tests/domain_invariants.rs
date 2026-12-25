use snipdraft::model::annotation::{Annotation, AnnotationError, Color};
use snipdraft::model::geometry::{CanvasTransform, GeometryError, IntRect, MonitorMapping, Point};

#[test]
fn int_rect_rejects_coordinate_overflow_and_exposes_read_only_geometry() {
    assert!(matches!(
        IntRect::new(i32::MAX, 0, 1, 1),
        Err(GeometryError::OutOfBounds)
    ));
    assert!(matches!(
        IntRect::new(0, i32::MAX, 1, 1),
        Err(GeometryError::OutOfBounds)
    ));
    let rect = IntRect::new(i32::MAX - 1, i32::MAX - 1, 1, 1).unwrap();
    assert_eq!(rect.x(), i32::MAX - 1);
    assert_eq!(rect.y(), i32::MAX - 1);
    assert_eq!(rect.width(), 1);
    assert_eq!(rect.height(), 1);
}

#[test]
fn monitor_mapping_rejects_invalid_state_and_overflowing_projection() {
    assert!(MonitorMapping::new(f64::NAN, 0.0, 1.0).is_err());
    assert!(MonitorMapping::new(0.0, f64::INFINITY, 1.0).is_err());
    assert!(MonitorMapping::new(0.0, 0.0, 0.0).is_err());
    assert!(MonitorMapping::new(0.0, 0.0, f64::NAN).is_err());
    let mapping = MonitorMapping::new(10.0, 20.0, 2.0).unwrap();
    assert_eq!(mapping.origin_x(), 10.0);
    assert_eq!(mapping.origin_y(), 20.0);
    assert_eq!(mapping.scale(), 2.0);
    let huge = MonitorMapping::new(f64::MAX, 0.0, 2.0).unwrap();
    assert!(
        huge.local_to_root(Point {
            x: f64::MAX,
            y: 0.0
        })
        .is_err()
    );
}

#[test]
fn canvas_transform_new_rejects_invalid_scale_and_offsets() {
    assert!(matches!(
        CanvasTransform::new(0.0, 0.0, 0.0),
        Err(GeometryError::InvalidDimensions)
    ));
    assert!(CanvasTransform::new(-1.0, 0.0, 0.0).is_err());
    assert!(CanvasTransform::new(f64::NAN, 0.0, 0.0).is_err());
    assert!(CanvasTransform::new(1.0, f64::INFINITY, 0.0).is_err());
    assert!(CanvasTransform::new(1.0, 0.0, f64::NAN).is_err());
    let transform = CanvasTransform::new(2.0, 10.0, 20.0).unwrap();
    assert_eq!(transform.scale(), 2.0);
    assert_eq!(transform.offset_x(), 10.0);
    assert_eq!(transform.offset_y(), 20.0);
}

#[test]
fn color_new_rejects_non_finite_and_out_of_range_components() {
    for (r, g, b, a) in [
        (f64::NAN, 0.0, 0.0, 1.0),
        (0.0, f64::INFINITY, 0.0, 1.0),
        (-0.01, 0.0, 0.0, 1.0),
        (0.0, 1.01, 0.0, 1.0),
        (0.0, 0.0, 0.5, -0.1),
        (0.0, 0.0, 0.5, 1.1),
    ] {
        assert_eq!(
            Color::new(r, g, b, a).unwrap_err(),
            AnnotationError::InvalidColor
        );
    }
    let color = Color::new(0.25, 0.5, 0.75, 1.0).unwrap();
    assert_eq!(color.r(), 0.25);
    assert_eq!(color.g(), 0.5);
    assert_eq!(color.b(), 0.75);
    assert_eq!(color.a(), 1.0);
    assert!(Color::new(0.0, 0.0, 0.0, 0.0).is_ok());
}

#[test]
fn annotation_constructors_validate_geometry_and_width() {
    let color = Color::RED;
    let point = Point { x: 1.0, y: 1.0 };
    let other = Point { x: 2.0, y: 2.0 };
    let rect = IntRect::new(0, 0, 2, 2).unwrap();

    assert_eq!(
        Annotation::stroke(vec![point], color, 3.0).unwrap_err(),
        AnnotationError::TooFewPoints
    );
    assert_eq!(
        Annotation::stroke(
            vec![
                point,
                Point {
                    x: f64::NAN,
                    y: 2.0
                }
            ],
            color,
            3.0
        )
        .unwrap_err(),
        AnnotationError::NonFinitePoint
    );
    assert_eq!(
        Annotation::arrow(point, point, color, 3.0).unwrap_err(),
        AnnotationError::ZeroLengthArrow
    );
    for width in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            Annotation::stroke(vec![point, other], color, width).unwrap_err(),
            AnnotationError::InvalidWidth
        );
        assert_eq!(
            Annotation::rectangle(rect, color, width).unwrap_err(),
            AnnotationError::InvalidWidth
        );
        assert_eq!(
            Annotation::arrow(point, other, color, width).unwrap_err(),
            AnnotationError::InvalidWidth
        );
    }
    assert!(Annotation::stroke(vec![point, other], color, 3.0).is_ok());
    assert!(Annotation::rectangle(rect, color, 3.0).is_ok());
    assert!(Annotation::arrow(point, other, color, 3.0).is_ok());
}
