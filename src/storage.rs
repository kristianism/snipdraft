use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use cairo::ImageSurface;
use chrono::{DateTime, Local};
use directories::UserDirs;
use tempfile::NamedTempFile;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("could not resolve the Pictures directory")]
    NoPicturesDirectory,
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("PNG encode failed: {0}")]
    Encode(String),
    #[error("could not create a unique filename in {0}")]
    Exhausted(PathBuf),
}

pub fn screenshot_dir_from(
    pictures_dir: Option<&Path>,
    home_dir: Option<&Path>,
) -> Result<PathBuf, StorageError> {
    let base = pictures_dir
        .map(Path::to_path_buf)
        .or_else(|| home_dir.map(|home| home.join("Pictures")))
        .ok_or(StorageError::NoPicturesDirectory)?;
    Ok(base.join("Snipdraft"))
}

pub fn default_screenshot_dir() -> Result<PathBuf, StorageError> {
    let user_dirs = UserDirs::new();
    let pictures = user_dirs
        .as_ref()
        .and_then(|dirs| dirs.picture_dir())
        .map(Path::to_path_buf);
    let home = user_dirs
        .as_ref()
        .map(|dirs| dirs.home_dir().to_path_buf())
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from));
    screenshot_dir_from(pictures.as_deref(), home.as_deref())
}

pub fn filename_for(now: &DateTime<Local>, sequence: u32, annotated: bool) -> String {
    let suffix = if annotated { "-annotated" } else { "" };
    format!(
        "snipdraft-{}-{sequence:02}{suffix}.png",
        now.format("%Y%m%d-%H%M%S-%3f")
    )
}

pub fn save_png_atomic(
    surface: &ImageSurface,
    dir: &Path,
    now: DateTime<Local>,
    annotated: bool,
) -> Result<PathBuf, StorageError> {
    save_png_atomic_with(surface, dir, now, annotated, |surface, writer| {
        surface
            .write_to_png(writer)
            .map_err(|error| StorageError::Encode(error.to_string()))
    })
}

pub fn save_png_atomic_with<F>(
    surface: &ImageSurface,
    dir: &Path,
    now: DateTime<Local>,
    annotated: bool,
    mut encode: F,
) -> Result<PathBuf, StorageError>
where
    F: FnMut(&ImageSurface, &mut NamedTempFile) -> Result<(), StorageError>,
{
    fs::create_dir_all(dir)?;
    for sequence in 0..100 {
        let path = dir.join(filename_for(&now, sequence, annotated));
        let mut temp = NamedTempFile::new_in(dir)?;
        encode(surface, &mut temp)?;
        temp.as_file().sync_all()?;
        match temp.persist_noclobber(&path) {
            Ok(_) => return Ok(path),
            Err(error) if error.error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(StorageError::Io(error.error)),
        }
    }
    Err(StorageError::Exhausted(dir.to_path_buf()))
}

pub fn write_png_to_writer<W: Write>(
    surface: &ImageSurface,
    writer: &mut W,
) -> Result<(), StorageError> {
    surface
        .write_to_png(writer)
        .map_err(|error| StorageError::Encode(error.to_string()))
}
