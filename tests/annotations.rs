use std::path::PathBuf;

use cairo::{Format, ImageSurface};
use snipdraft::model::annotation::{Annotation, AnnotationError, Color, arrow_head_points};
use snipdraft::model::document::Document;
use snipdraft::model::geometry::{IntRect, Point};

fn document() -> Document {
    Document::new(
        ImageSurface::create(Format::ARgb32, 40, 40).unwrap(),
        PathBuf::from("/tmp/snipdraft-test.png"),
    )
}

#[test]
fn annotation_palette_keeps_red_default_and_five_distinct_colors() {
    assert_eq!(Color::default(), Color::RED);
    let palette = Color::PALETTE;
    assert_eq!(palette.len(), 5);
    assert_eq!(palette[0], Color::RED);
    for (index, color) in palette.iter().enumerate() {
        assert_eq!(color.a(), 1.0);
        for other in &palette[index + 1..] {
            assert_ne!(color, other, "palette colors must be distinct");
        }
    }
    let expected = [
        (217, 48, 37),
        (184, 110, 0),
        (30, 142, 79),
        (31, 111, 235),
        (154, 79, 208),
    ];
    for (color, (red, green, blue)) in palette.iter().zip(expected) {
        assert!((color.r() * 255.0 - f64::from(red)).abs() < 0.01);
        assert!((color.g() * 255.0 - f64::from(green)).abs() < 0.01);
        assert!((color.b() * 255.0 - f64::from(blue)).abs() < 0.01);
    }
}

fn stroke() -> Annotation {
    Annotation::stroke(
        vec![Point { x: 5.0, y: 5.0 }, Point { x: 15.0, y: 5.0 }],
        Color::RED,
        3.0,
    )
    .expect("valid stroke")
}

fn rectangle() -> Annotation {
    Annotation::rectangle(
        IntRect::new(10, 10, 15, 12).expect("valid rectangle"),
        Color::RED,
        3.0,
    )
    .expect("valid annotation rectangle")
}

fn arrow() -> Annotation {
    Annotation::arrow(
        Point { x: 5.0, y: 20.0 },
        Point { x: 25.0, y: 20.0 },
        Color::RED,
        3.0,
    )
    .expect("valid arrow")
}

fn line() -> Annotation {
    Annotation::line(
        Point { x: 5.0, y: 25.0 },
        Point { x: 25.0, y: 25.0 },
        Color::RED,
        3.0,
    )
    .expect("valid line")
}

#[test]
fn undo_removes_only_the_last_completed_annotation() {
    let mut doc = document();
    doc.add_annotation(rectangle());
    doc.add_annotation(stroke());
    doc.add_annotation(arrow());
    assert_eq!(doc.annotations().len(), 3);
    assert!(doc.undo());
    assert_eq!(doc.annotations().len(), 2);
    assert_eq!(doc.annotations()[0], rectangle());
    assert_eq!(doc.annotations()[1], stroke());
}

#[test]
fn clear_removes_all_annotations_as_one_undoable_action() {
    let mut doc = document();
    doc.add_annotation(rectangle());
    doc.add_annotation(stroke());
    doc.mark_saved();
    assert!(!doc.is_dirty());

    assert!(doc.clear_annotations());
    assert_eq!(doc.annotations(), []);
    assert!(doc.is_dirty());

    assert!(doc.undo());
    assert_eq!(doc.annotations().len(), 2);
    assert!(!doc.is_dirty());
}

#[test]
fn empty_undo_is_a_noop() {
    let mut doc = document();
    assert!(!doc.undo());
    assert_eq!(doc.annotations(), []);
}

#[test]
fn arrow_head_points_follow_a_reversed_arrow() {
    let forward = arrow_head_points(Point { x: 2.0, y: 5.0 }, Point { x: 12.0, y: 5.0 }, 3.0);
    assert!(forward[0].x < 12.0 && forward[1].x < 12.0);
    assert!(forward[0].x.is_finite() && forward[0].y.is_finite());
    let reversed = arrow_head_points(Point { x: 12.0, y: 5.0 }, Point { x: 2.0, y: 5.0 }, 3.0);
    assert!(reversed[0].x > 2.0 && reversed[1].x > 2.0);
    let head_length = (12.0_f64 - forward[0].x).hypot(forward[0].y - 5.0);
    assert!((head_length - 12.0).abs() < 0.001);
}

#[test]
fn ellipse_requires_a_positive_finite_width() {
    let rect = IntRect::new(10, 10, 15, 12).expect("valid rectangle");
    for width in [0.0, -1.0, f64::INFINITY, f64::NAN] {
        assert_eq!(
            Annotation::ellipse(rect, Color::PURPLE, width).unwrap_err(),
            AnnotationError::InvalidWidth
        );
    }
    Annotation::ellipse(rect, Color::PURPLE, 3.0).unwrap();
}

#[test]
fn zero_length_arrow_is_rejected() {
    let error = Annotation::arrow(
        Point { x: 8.0, y: 8.0 },
        Point { x: 8.0, y: 8.0 },
        Color::RED,
        3.0,
    )
    .unwrap_err();
    assert_eq!(error, AnnotationError::ZeroLengthArrow);
    let points = arrow_head_points(Point { x: 8.0, y: 8.0 }, Point { x: 8.0, y: 8.0 }, 3.0);
    assert!(
        points
            .iter()
            .all(|point| point.x.is_finite() && point.y.is_finite())
    );
}

#[test]
fn line_requires_distinct_finite_endpoints_and_positive_width() {
    assert_eq!(
        Annotation::line(
            Point { x: 4.0, y: 4.0 },
            Point { x: 4.0, y: 4.0 },
            Color::BLUE,
            3.0,
        )
        .unwrap_err(),
        AnnotationError::ZeroLengthLine
    );
    assert_eq!(
        Annotation::line(
            Point {
                x: f64::NAN,
                y: 4.0
            },
            Point { x: 10.0, y: 4.0 },
            Color::BLUE,
            3.0,
        )
        .unwrap_err(),
        AnnotationError::NonFinitePoint
    );
    for width in [0.0, -1.0, f64::INFINITY, f64::NAN] {
        assert_eq!(
            Annotation::line(
                Point { x: 4.0, y: 4.0 },
                Point { x: 10.0, y: 4.0 },
                Color::BLUE,
                width,
            )
            .unwrap_err(),
            AnnotationError::InvalidWidth
        );
    }
    assert_eq!(line(), line());
}

#[test]
fn non_positive_or_non_finite_width_is_rejected() {
    for width in [0.0, -1.0, f64::INFINITY, f64::NAN] {
        assert_eq!(
            Annotation::arrow(
                Point { x: 1.0, y: 1.0 },
                Point { x: 10.0, y: 1.0 },
                Color::RED,
                width,
            )
            .unwrap_err(),
            AnnotationError::InvalidWidth
        );
    }
}

#[test]
fn undo_back_to_the_saved_revision_clears_the_dirty_flag() {
    let mut doc = document();
    assert!(!doc.is_dirty());
    doc.add_annotation(rectangle());
    assert!(doc.is_dirty());
    doc.mark_saved();
    assert!(!doc.is_dirty());
    doc.add_annotation(stroke());
    assert!(doc.is_dirty());
    assert!(doc.undo());
    assert!(!doc.is_dirty());
    assert_eq!(doc.annotations().len(), 1);
}

#[test]
fn editing_after_undo_is_dirty_even_when_the_revision_number_repeats() {
    let mut doc = document();
    doc.add_annotation(rectangle());
    doc.mark_saved();
    assert!(doc.undo());
    assert!(doc.is_dirty());
    assert_eq!(doc.annotations(), []);
    doc.add_annotation(arrow());
    assert!(
        doc.is_dirty(),
        "a new annotation after undo must not reuse the saved revision"
    );
    assert_eq!(doc.annotations(), [arrow()]);
}
