//! Non-destructive captured document model with annotation history.

use std::path::{Path, PathBuf};

use cairo::ImageSurface;

use crate::model::annotation::Annotation;

struct HistoryEntry {
    annotations: Vec<Annotation>,
    revision: u64,
}

impl std::fmt::Debug for Document {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Document")
            .field(
                "surface",
                &format_args!("{}x{}", self.surface.width(), self.surface.height()),
            )
            .field("original_path", &self.original_path)
            .field("annotations", &self.annotations.len())
            .field("history", &self.history.len())
            .field("revision", &self.revision)
            .field("next_revision", &self.next_revision)
            .field("saved_revision", &self.saved_revision)
            .finish()
    }
}

/// Captured image, its original file path, and undoable annotation history.
pub struct Document {
    surface: ImageSurface,
    original_path: PathBuf,
    annotations: Vec<Annotation>,
    history: Vec<HistoryEntry>,
    revision: u64,
    next_revision: u64,
    saved_revision: u64,
}

impl Document {
    /// Creates an empty document over a captured surface and its saved path.
    #[must_use]
    pub fn new(surface: ImageSurface, original_path: PathBuf) -> Self {
        Self {
            surface,
            original_path,
            annotations: Vec::new(),
            history: Vec::new(),
            revision: 0,
            next_revision: 1,
            saved_revision: 0,
        }
    }

    fn advance_revision(&mut self) -> u64 {
        let revision = self.next_revision;
        self.next_revision = self.next_revision.wrapping_add(1);
        revision
    }

    /// Returns the captured image surface.
    #[must_use]
    pub fn surface(&self) -> &ImageSurface {
        &self.surface
    }

    /// Returns the path where the original capture was saved.
    #[must_use]
    pub fn original_path(&self) -> &Path {
        &self.original_path
    }

    /// Returns the committed annotation list in drawing order.
    #[must_use]
    pub fn annotations(&self) -> &[Annotation] {
        &self.annotations
    }

    /// Commits a validated annotation and records one undo entry.
    pub fn add_annotation(&mut self, annotation: Annotation) {
        self.history.push(HistoryEntry {
            annotations: self.annotations.clone(),
            revision: self.revision,
        });
        self.annotations.push(annotation);
        self.revision = self.advance_revision();
    }

    /// Clears all annotations as one undoable action, if any are present.
    pub fn clear_annotations(&mut self) -> bool {
        if self.annotations.is_empty() {
            return false;
        }
        self.history.push(HistoryEntry {
            annotations: self.annotations.clone(),
            revision: self.revision,
        });
        self.annotations.clear();
        self.revision = self.advance_revision();
        true
    }

    /// Restores the previous annotation state; returns false when history is empty.
    pub fn undo(&mut self) -> bool {
        let Some(entry) = self.history.pop() else {
            return false;
        };
        self.annotations = entry.annotations;
        self.revision = entry.revision;
        true
    }

    /// Returns whether another undo entry is available.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    /// Marks the current revision as saved.
    pub fn mark_saved(&mut self) {
        self.saved_revision = self.revision;
    }

    /// Returns whether annotations changed since the last save.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.revision != self.saved_revision
    }
}
