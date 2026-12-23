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
            .field("revision", &self.revision)
            .field("saved_revision", &self.saved_revision)
            .finish()
    }
}

pub struct Document {
    surface: ImageSurface,
    original_path: PathBuf,
    annotations: Vec<Annotation>,
    history: Vec<HistoryEntry>,
    revision: u64,
    saved_revision: u64,
}

impl Document {
    pub fn new(surface: ImageSurface, original_path: PathBuf) -> Self {
        Self {
            surface,
            original_path,
            annotations: Vec::new(),
            history: Vec::new(),
            revision: 0,
            saved_revision: 0,
        }
    }

    pub fn surface(&self) -> &ImageSurface {
        &self.surface
    }

    pub fn original_path(&self) -> &Path {
        &self.original_path
    }

    pub fn annotations(&self) -> &[Annotation] {
        &self.annotations
    }

    pub fn add_annotation(&mut self, annotation: Annotation) -> bool {
        if !annotation.is_committable() {
            return false;
        }
        self.history.push(HistoryEntry {
            annotations: self.annotations.clone(),
            revision: self.revision,
        });
        self.annotations.push(annotation);
        self.revision += 1;
        true
    }

    pub fn clear_annotations(&mut self) -> bool {
        if self.annotations.is_empty() {
            return false;
        }
        self.history.push(HistoryEntry {
            annotations: self.annotations.clone(),
            revision: self.revision,
        });
        self.annotations.clear();
        self.revision += 1;
        true
    }

    pub fn undo(&mut self) -> bool {
        let Some(entry) = self.history.pop() else {
            return false;
        };
        self.annotations = entry.annotations;
        self.revision = entry.revision;
        true
    }

    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    pub fn mark_saved(&mut self) {
        self.saved_revision = self.revision;
    }

    pub fn is_dirty(&self) -> bool {
        self.revision != self.saved_revision
    }
}
