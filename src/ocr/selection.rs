use crate::model::geometry::{IntRect, Point};
use crate::ocr::OcrLine;

#[derive(Debug, Clone)]
pub struct TextSelection {
    lines: Vec<OcrLine>,
    selected: Vec<bool>,
}

impl TextSelection {
    pub fn new(lines: Vec<OcrLine>) -> Self {
        let selected = vec![false; lines.len()];
        Self { lines, selected }
    }

    pub fn lines(&self) -> &[OcrLine] {
        &self.lines
    }

    pub fn is_selected(&self, index: usize) -> bool {
        self.selected.get(index).copied().unwrap_or(false)
    }

    pub fn selected_count(&self) -> usize {
        self.selected.iter().filter(|selected| **selected).count()
    }

    pub fn selected_text(&self) -> String {
        self.lines
            .iter()
            .zip(self.selected.iter())
            .filter(|(_, selected)| **selected)
            .map(|(line, _)| line.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn select_all(&mut self) {
        self.selected.fill(true);
    }

    pub fn clear(&mut self) {
        self.selected.fill(false);
    }

    pub fn set_selected(&mut self, index: usize, selected: bool) -> bool {
        let Some(slot) = self.selected.get_mut(index) else {
            return false;
        };
        let changed = *slot != selected;
        *slot = selected;
        changed
    }

    pub fn toggle(&mut self, index: usize) -> bool {
        let Some(slot) = self.selected.get_mut(index) else {
            return false;
        };
        *slot = !*slot;
        *slot
    }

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
