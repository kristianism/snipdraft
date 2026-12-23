use std::path::PathBuf;

use cairo::{Format, ImageSurface};
use snipdraft::model::annotation::{Annotation, Color, arrow_head_points};
use snipdraft::model::document::Document;
use snipdraft::model::geometry::{IntRect, Point};

fn document() -> Document {
    Document::new(
        ImageSurface::create(Format::ARgb32, 40, 40).unwrap(),
        PathBuf::from("/tmp/snipdraft-test.png"),
    )
}

fn stroke() -> Annotation {
    Annotation::Stroke {
        points: vec![Point { x: 5.0, y: 5.0 }, Point { x: 15.0, y: 5.0 }],
        color: Color::RED,
        width: 3.0,
    }
}

fn rectangle() -> Annotation {
    Annotation::Rectangle {
        rect: IntRect {
            x: 10,
            y: 10,
            width: 15,
            height: 12,
        },
        color: Color::RED,
        width: 3.0,
    }
}

fn arrow() -> Annotation {
    Annotation::Arrow {
        start: Point { x: 5.0, y: 20.0 },
        end: Point { x: 25.0, y: 20.0 },
        color: Color::RED,
        width: 3.0,
    }
}

#[test]
fn undo_removes_only_the_last_completed_annotation() {
    let mut doc = document();
    assert!(doc.add_annotation(rectangle()));
    assert!(doc.add_annotation(stroke()));
    assert!(doc.add_annotation(arrow()));
    assert_eq!(doc.annotations().len(), 3);
    assert!(doc.undo());
    assert_eq!(doc.annotations().len(), 2);
    assert_eq!(doc.annotations()[0], rectangle());
    assert_eq!(doc.annotations()[1], stroke());
}

#[test]
fn clear_removes_all_annotations_as_one_undoable_action() {
    let mut doc = document();
    assert!(doc.add_annotation(rectangle()));
    assert!(doc.add_annotation(stroke()));
    doc.mark_saved();
    assert!(!doc.is_dirty());

    assert!(doc.clear_annotations());
    assert!(doc.annotations().is_empty());
    assert!(doc.is_dirty());

    assert!(doc.undo());
    assert_eq!(doc.annotations().len(), 2);
    assert!(!doc.is_dirty());
}

#[test]
fn empty_undo_is_a_noop() {
    let mut doc = document();
    assert!(!doc.undo());
    assert!(doc.annotations().is_empty());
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
fn zero_length_arrow_is_not_committed() {
    let mut doc = document();
    let annotation = Annotation::Arrow {
        start: Point { x: 8.0, y: 8.0 },
        end: Point { x: 8.0, y: 8.0 },
        color: Color::RED,
        width: 3.0,
    };
    assert!(!doc.add_annotation(annotation));
    assert!(doc.annotations().is_empty());
    assert!(!doc.undo());
    let points = arrow_head_points(Point { x: 8.0, y: 8.0 }, Point { x: 8.0, y: 8.0 }, 3.0);
    assert!(
        points
            .iter()
            .all(|point| point.x.is_finite() && point.y.is_finite())
    );
}

#[test]
fn non_positive_or_non_finite_width_is_rejected() {
    let mut doc = document();
    for width in [0.0, -1.0, f64::INFINITY, f64::NAN] {
        let annotation = Annotation::Arrow {
            start: Point { x: 1.0, y: 1.0 },
            end: Point { x: 10.0, y: 1.0 },
            color: Color::RED,
            width,
        };
        assert!(!doc.add_annotation(annotation));
    }
    assert!(doc.annotations().is_empty());
}

#[test]
fn undo_back_to_the_saved_revision_clears_the_dirty_flag() {
    let mut doc = document();
    assert!(!doc.is_dirty());
    assert!(doc.add_annotation(rectangle()));
    assert!(doc.is_dirty());
    doc.mark_saved();
    assert!(!doc.is_dirty());
    assert!(doc.add_annotation(stroke()));
    assert!(doc.is_dirty());
    assert!(doc.undo());
    assert!(!doc.is_dirty());
    assert_eq!(doc.annotations().len(), 1);
}
