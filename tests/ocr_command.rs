use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

use tempfile::tempdir;

use snipdraft::ocr::OcrError;
use snipdraft::ocr::tesseract::{TESSERACT_ARGS, Tesseract};
use snipdraft::runtime::block_on;

const FIXTURE: &str = include_str!("fixtures/tesseract-sample.tsv");

fn write_executable(path: &std::path::Path, content: &str) {
    fs::write(path, content).unwrap();
    let mut permissions = fs::metadata(path).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).unwrap();
}

#[test]
fn missing_tesseract_returns_install_guidance() {
    let dir = tempdir().unwrap();
    let program = dir.path().join("missing-tesseract");
    let error = block_on(
        Tesseract::with_program(program.into_os_string(), Duration::from_secs(1))
            .recognize_png(vec![]),
    )
    .unwrap_err();
    assert!(matches!(error, OcrError::NotInstalled));
    assert!(
        error
            .to_string()
            .contains("Install tesseract-ocr and tesseract-ocr-eng")
    );
}

#[test]
fn timeout_kills_the_ocr_child() {
    let dir = tempdir().unwrap();
    let script = dir.path().join("fake-tesseract");
    write_executable(&script, "#!/bin/sh\nexec sleep 5\n");
    let start = Instant::now();
    let error = block_on(
        Tesseract::with_program(script.into_os_string(), Duration::from_millis(120))
            .recognize_png(vec![1, 2, 3]),
    )
    .unwrap_err();
    assert!(matches!(error, OcrError::Timeout));
    assert!(start.elapsed() < Duration::from_secs(2));
}

#[test]
fn tesseract_uses_expected_arguments_and_parses_output() {
    let dir = tempdir().unwrap();
    let args_file = dir.path().join("args.txt");
    let script = dir.path().join("fake-tesseract");
    let content = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\ncat >/dev/null\ncat <<'EOF'\n{}\nEOF\n",
        args_file.display(),
        FIXTURE
    );
    write_executable(&script, &content);

    let lines = block_on(
        Tesseract::with_program(script.into_os_string(), Duration::from_secs(2))
            .recognize_png(vec![1, 2, 3]),
    )
    .unwrap();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].text, "Hello world");

    let recorded = fs::read_to_string(&args_file).unwrap();
    let args: Vec<&str> = recorded.lines().collect();
    assert_eq!(args, TESSERACT_ARGS);
}
