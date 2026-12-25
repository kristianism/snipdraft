//! Selectable OCR line state and hit-testing helpers.

use crate::model::geometry::{IntRect, Point};
use crate::ocr::OcrLine;

/// OCR lines paired with per-line selection flags.
#[derive(Debug, Clone)]
pub struct TextSelection {
    lines: Vec<OcrLine>,
    selected: Vec<bool>,
}

impl TextSelection {
    /// Creates a selection over OCR lines with nothing selected.
    #[must_use]
    pub fn new(lines: Vec<OcrLine>) -> Self {
        let selected = vec![false; lines.len()];
        Self { lines, selected }
    }

    /// Returns the OCR lines in display order.
    #[must_use]
    pub fn lines(&self) -> &[OcrLine] {
        &self.lines
    }

    /// Returns whether the line at `index` is selected.
    #[must_use]
    pub fn is_selected(&self, index: usize) -> bool {
        self.selected.get(index).copied().unwrap_or(false)
    }

    /// Returns the number of selected lines.
    #[must_use]
    pub fn selected_count(&self) -> usize {
        self.selected.iter().filter(|selected| **selected).count()
    }

    /// Joins selected line texts with newline separators.
    #[must_use]
    pub fn selected_text(&self) -> String {
        self.lines
            .iter()
            .zip(self.selected.iter())
            .filter(|(_, selected)| **selected)
            .map(|(line, _)| line.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Selects every OCR line.
    pub fn select_all(&mut self) {
        self.selected.fill(true);
    }

    /// Clears the selection for every OCR line.
    pub fn clear(&mut self) {
        self.selected.fill(false);
    }

    /// Sets the selection state for one line and returns whether it changed.
    pub fn set_selected(&mut self, index: usize, selected: bool) -> bool {
        let Some(slot) = self.selected.get_mut(index) else {
            return false;
        };
        let changed = *slot != selected;
        *slot = selected;
        changed
    }

    /// Toggles one line's selection and returns the new state.
    pub fn toggle(&mut self, index: usize) -> bool {
        let Some(slot) = self.selected.get_mut(index) else {
            return false;
        };
        *slot = !*slot;
        *slot
    }

    /// Selects lines intersecting `rect` and returns whether any state changed.
    pub fn select_intersecting(&mut self, rect: IntRect) -> bool {
        let mut changed = false;
        for (line, slot) in self.lines.iter().zip(self.selected.iter_mut()) {
            let intersects = rects_intersect(rect, line.bounds);
            if *slot != intersects {
                *slot = intersects;
                changed = true;
            }
        }
        changed
    }

    /// Returns the index of the first line whose bounds contain `point`.
    #[must_use]
    pub fn line_at(&self, point: Point) -> Option<usize> {
        self.lines.iter().position(|line| {
            let bounds = line.bounds;
            let left = f64::from(bounds.x());
            let top = f64::from(bounds.y());
            let right = left + f64::from(bounds.width());
            let bottom = top + f64::from(bounds.height());
            point.x >= left && point.x < right && point.y >= top && point.y < bottom
        })
    }
}

fn rects_intersect(a: IntRect, b: IntRect) -> bool {
    i64::from(a.x()) < i64::from(b.x()) + i64::from(b.width())
        && i64::from(b.x()) < i64::from(a.x()) + i64::from(a.width())
        && i64::from(a.y()) < i64::from(b.y()) + i64::from(b.height())
        && i64::from(b.y()) < i64::from(a.y()) + i64::from(a.height())
}
