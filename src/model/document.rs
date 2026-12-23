use std::path::{Path, PathBuf};

use cairo::ImageSurface;

impl std::fmt::Debug for Document {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Document")
            .field(
                "surface",
                &format_args!("{}x{}", self.surface.width(), self.surface.height()),
            )
            .field("original_path", &self.original_path)
            .finish()
    }
}

pub struct Document {
    surface: ImageSurface,
    original_path: PathBuf,
}

impl Document {
    pub fn new(surface: ImageSurface, original_path: PathBuf) -> Self {
        Self {
            surface,
            original_path,
        }
    }

    pub fn surface(&self) -> &ImageSurface {
        &self.surface
    }

    pub fn original_path(&self) -> &Path {
        &self.original_path
    }
}
