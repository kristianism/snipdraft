use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use cairo::{Format, ImageSurface};
use chrono::{Local, TimeZone};
use tempfile::tempdir;

use snipdraft::app::autosave_and_open_editor;
use snipdraft::storage::{
    MAX_FILENAME_SEQUENCE, StorageError, filename_for, save_png_atomic, save_png_atomic_with,
    screenshot_dir_from,
};

fn empty_surface() -> ImageSurface {
    ImageSurface::create(Format::ARgb32, 2, 2).unwrap()
}

#[test]
fn dedicated_directory_is_under_pictures() {
    assert_eq!(
        screenshot_dir_from(Some(Path::new("/home/test/Pictures")), None).unwrap(),
        PathBuf::from("/home/test/Pictures/Snipdraft")
    );
    assert_eq!(
        screenshot_dir_from(None, Some(Path::new("/home/test"))).unwrap(),
        PathBuf::from("/home/test/Pictures/Snipdraft")
    );
    screenshot_dir_from(None, None).unwrap_err();
}

#[test]
fn filename_has_expected_sequence_and_annotation_suffix() {
    let now = Local
        .with_ymd_and_hms(2026, 12, 23, 12, 0, 0)
        .single()
        .unwrap();
    assert_eq!(
        filename_for(&now, 0, false),
        "snipdraft-20261223-120000-000-00.png"
    );
    assert_eq!(
        filename_for(&now, 1, true),
        "snipdraft-20261223-120000-000-01-annotated.png"
    );
}

#[test]
fn saving_twice_never_replaces_the_first_capture() {
    let dir = tempdir().unwrap();
    let surface = empty_surface();
    let now = Local
        .with_ymd_and_hms(2026, 12, 23, 12, 0, 0)
        .single()
        .unwrap();
    let first = save_png_atomic(&surface, dir.path(), now, false).unwrap();
    let first_bytes = std::fs::read(&first).unwrap();
    let second = save_png_atomic(&surface, dir.path(), now, false).unwrap();
    assert_ne!(first, second);
    assert_eq!(std::fs::read(&first).unwrap(), first_bytes);
    assert!(
        first
            .file_name()
            .unwrap()
            .to_string_lossy()
            .ends_with("-00.png")
    );
    assert!(
        second
            .file_name()
            .unwrap()
            .to_string_lossy()
            .ends_with("-01.png")
    );
}

#[test]
fn failed_encode_leaves_no_final_file() {
    let dir = tempdir().unwrap();
    let surface = empty_surface();
    let now = Local
        .with_ymd_and_hms(2026, 12, 23, 12, 0, 0)
        .single()
        .unwrap();
    let result = save_png_atomic_with(&surface, dir.path(), now, false, |_, _| {
        Err(StorageError::Encode("synthetic failure".into()))
    });
    assert!(matches!(result, Err(StorageError::Encode(_))));
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn editor_is_not_opened_when_original_autosave_fails() {
    let mut opened = 0;
    let result = autosave_and_open_editor(
        empty_surface(),
        |_| {
            Err(StorageError::Io(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "synthetic write failure",
            )))
        },
        |_| opened += 1,
    );
    assert!(result.is_err());
    assert_eq!(opened, 0);
    let message = result.unwrap_err().to_string();
    assert!(message.contains("Could not save the capture. No screenshot file was created."));
}

#[test]
fn editor_is_opened_after_original_autosave_succeeds() {
    let mut opened_path = None;
    let path = PathBuf::from("/tmp/snipdraft-test.png");
    let document = autosave_and_open_editor(
        empty_surface(),
        |_| Ok(path.clone()),
        |doc| opened_path = Some(doc.original_path().to_path_buf()),
    )
    .unwrap();
    assert_eq!(document.original_path(), path);
    assert_eq!(opened_path.as_deref(), Some(path.as_path()));
}

#[test]
fn exhausted_sequence_returns_error_without_overwriting_existing_files() {
    let dir = tempdir().unwrap();
    let surface = empty_surface();
    let now = Local
        .with_ymd_and_hms(2026, 12, 23, 12, 0, 0)
        .single()
        .unwrap();
    for sequence in 0..MAX_FILENAME_SEQUENCE {
        fs::write(
            dir.path().join(filename_for(&now, sequence, false)),
            b"keep",
        )
        .unwrap();
    }
    let result = save_png_atomic(&surface, dir.path(), now, false);
    assert!(matches!(result, Err(StorageError::Exhausted(_))));
    let first = dir.path().join(filename_for(&now, 0, false));
    assert_eq!(fs::read(first).unwrap(), b"keep");
}
