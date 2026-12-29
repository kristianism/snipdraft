//! Local Tesseract process invocation and TSV decoding.

use std::ffi::OsString;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::AsyncWriteExt;

use crate::ocr::tsv::parse_tsv;
use crate::ocr::{OcrError, OcrLine};

/// Only bundled OCR language model; INTENT promises English initially.
pub const OCR_LANGUAGE: &str = "eng";

/// Tesseract page-segmentation mode 11 (sparse text) for isolated UI labels.
pub const OCR_PSM_SPARSE_TEXT: &str = "11";

/// Maximum time for one local OCR process before it is killed.
pub const OCR_TIMEOUT: Duration = Duration::from_secs(30);

/// Fixed arguments passed to Tesseract for stdin-to-stdout TSV output.
pub const TESSERACT_ARGS: [&str; 7] = [
    "stdin",
    "stdout",
    "-l",
    OCR_LANGUAGE,
    "--psm",
    OCR_PSM_SPARSE_TEXT,
    "tsv",
];

/// Local Tesseract executable configuration with a request timeout.
#[derive(Debug, Clone)]
pub struct Tesseract {
    program: OsString,
    timeout: Duration,
}

impl Default for Tesseract {
    fn default() -> Self {
        Self {
            program: OsString::from("tesseract"),
            timeout: OCR_TIMEOUT,
        }
    }
}

impl Tesseract {
    /// Creates a Tesseract runner using `tesseract` on `PATH` and the default 30-second timeout.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a Tesseract runner with an explicit executable and timeout.
    pub fn with_program(program: impl Into<OsString>, timeout: Duration) -> Self {
        Self {
            program: program.into(),
            timeout,
        }
    }

    /// Runs local Tesseract on PNG bytes and parses recognized OCR lines.
    ///
    /// # Errors
    ///
    /// Returns [`OcrError::NotInstalled`] when the binary is missing,
    /// [`OcrError::Timeout`] when the child exceeds the configured timeout,
    /// [`OcrError::Process`] on a non-zero exit, [`OcrError::EmptyOutput`] when
    /// stdout is empty, or [`OcrError::Parse`] for invalid UTF-8/TSV.
    pub async fn recognize_png(&self, png: Vec<u8>) -> Result<Vec<OcrLine>, OcrError> {
        let mut command = tokio::process::Command::new(&self.program);
        command
            .args(TESSERACT_ARGS)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        let mut child = command.spawn().map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                OcrError::NotInstalled
            } else {
                OcrError::Process(error.to_string())
            }
        })?;
        let mut stdin = child
            .stdin
            .take()
            .ok_or_else(|| OcrError::Process("missing stdin pipe".into()))?;
        let write_task = tokio::spawn(async move {
            stdin.write_all(&png).await?;
            stdin.shutdown().await?;
            Ok::<(), std::io::Error>(())
        });
        let output = match tokio::time::timeout(self.timeout, child.wait_with_output()).await {
            Ok(Ok(output)) => output,
            Ok(Err(error)) => {
                write_task.abort();
                return Err(OcrError::Process(error.to_string()));
            }
            Err(_) => {
                write_task.abort();
                return Err(OcrError::Timeout);
            }
        };
        write_task.abort();
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(OcrError::Process(format!(
                "tesseract exited with {}: {}",
                output.status,
                stderr.trim()
            )));
        }
        if output.stdout.is_empty() {
            return Err(OcrError::EmptyOutput);
        }
        let text =
            String::from_utf8(output.stdout).map_err(|error| OcrError::Parse(error.to_string()))?;
        parse_tsv(&text)
    }
}
