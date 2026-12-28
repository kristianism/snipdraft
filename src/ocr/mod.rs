//! Local OCR result types and Tesseract-backed parsing modules.

pub mod preprocess;
pub mod selection;
pub mod tesseract;
pub mod tsv;

use thiserror::Error;

use crate::model::geometry::IntRect;

/// One recognized OCR word with its image-space bounds.
#[derive(Debug, Clone, PartialEq)]
pub struct OcrWord {
    /// Recognized word text.
    pub text: String,
    /// Word bounding box in image pixels.
    pub bounds: IntRect,
    /// Tesseract confidence value.
    pub confidence: f32,
}

/// One recognized OCR line with union bounds and constituent words.
#[derive(Debug, Clone, PartialEq)]
pub struct OcrLine {
    /// Zero-based line identifier within the parse result.
    pub id: u64,
    /// Joined line text.
    pub text: String,
    /// Union bounding box of the line's words in image pixels.
    pub bounds: IntRect,
    /// Mean word confidence for the line.
    pub confidence: f32,
    /// Recognized words belonging to the line.
    pub words: Vec<OcrWord>,
}

/// Failures from launching, running, or parsing local OCR.
#[derive(Debug, Error)]
pub enum OcrError {
    /// The Tesseract executable was not found on `PATH`.
    #[error("Install tesseract-ocr and tesseract-ocr-eng to read text from screenshots.")]
    NotInstalled,
    /// Tesseract did not finish within the request timeout.
    #[error("OCR timed out")]
    Timeout,
    /// Tesseract exited with an error or could not be spawned.
    #[error("OCR process failed: {0}")]
    Process(String),
    /// Tesseract succeeded but produced no output.
    #[error("OCR returned no output")]
    EmptyOutput,
    /// Tesseract TSV output could not be decoded or contained invalid bounds.
    #[error("OCR output could not be parsed: {0}")]
    Parse(String),
    /// The image could not be prepared for local OCR.
    #[error("OCR image preparation failed: {0}")]
    Prepare(String),
}
