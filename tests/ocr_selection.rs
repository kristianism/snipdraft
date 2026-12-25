use snipdraft::model::geometry::{IntRect, Point};
use snipdraft::ocr::OcrLine;
use snipdraft::ocr::selection::TextSelection;

fn line(id: u64, text: &str, bounds: IntRect) -> OcrLine {
    OcrLine {
        id,
        text: text.to_string(),
        bounds,
        confidence: 90.0,
        words: Vec::new(),
    }
}

fn sample_lines() -> Vec<OcrLine> {
    vec![
        line(0, "Hello world", IntRect::new(10, 20, 55, 14).unwrap()),
        line(1, "Second line", IntRect::new(10, 50, 70, 14).unwrap()),
        line(2, "Third line", IntRect::new(10, 80, 60, 14).unwrap()),
    ]
}

#[test]
fn new_selection_starts_with_nothing_selected() {
    let selection = TextSelection::new(sample_lines());
    assert_eq!(selection.selected_count(), 0);
    assert_eq!(selection.selected_text(), "");
}

#[test]
fn toggle_and_selected_text_use_one_newline_between_lines() {
    let mut selection = TextSelection::new(sample_lines());
    assert!(selection.toggle(0));
    assert!(selection.toggle(2));
    assert_eq!(selection.selected_count(), 2);
    assert_eq!(selection.selected_text(), "Hello world\nThird line");
    assert_eq!(selection.line_at(Point { x: 20.0, y: 55.0 }), Some(1));
}

#[test]
fn select_intersecting_selects_only_touched_lines() {
    let mut selection = TextSelection::new(sample_lines());
    let changed = selection.select_intersecting(IntRect::new(0, 45, 100, 25).unwrap());
    assert!(changed);
    assert!(!selection.is_selected(0));
    assert!(selection.is_selected(1));
    assert!(!selection.is_selected(2));
    assert_eq!(selection.selected_text(), "Second line");
}

#[test]
fn select_all_and_clear_cover_the_whole_result() {
    let mut selection = TextSelection::new(sample_lines());
    selection.select_all();
    assert_eq!(selection.selected_count(), 3);
    assert_eq!(
        selection.selected_text(),
        "Hello world\nSecond line\nThird line"
    );
    selection.clear();
    assert_eq!(selection.selected_count(), 0);
    assert!(!selection.toggle(99));
}

#[test]
fn extreme_line_bounds_hit_test_without_overflow() {
    let selection = TextSelection::new(vec![line(
        0,
        "edge",
        IntRect::new(i32::MAX - 100, i32::MAX - 100, 100, 100).unwrap(),
    )]);
    assert_eq!(
        selection.line_at(Point {
            x: f64::from(i32::MAX) - 1.0,
            y: f64::from(i32::MAX) - 1.0,
        }),
        Some(0)
    );
    assert_eq!(selection.line_at(Point { x: 1.0, y: 1.0 }), None);
}
