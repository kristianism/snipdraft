pub mod selection;
pub mod tesseract;
pub mod tsv;

use thiserror::Error;

use crate::model::geometry::IntRect;

#[derive(Debug, Clone, PartialEq)]
pub struct OcrWord {
    pub text: String,
    pub bounds: IntRect,
    pub confidence: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OcrLine {
    pub id: u64,
    pub text: String,
    pub bounds: IntRect,
    pub confidence: f32,
    pub words: Vec<OcrWord>,
}

#[derive(Debug, Error)]
pub enum OcrError {
    #[error("Install tesseract-ocr and tesseract-ocr-eng to read text from screenshots.")]
    NotInstalled,
    #[error("OCR timed out")]
    Timeout,
    #[error("OCR process failed: {0}")]
    Process(String),
    #[error("OCR returned no output")]
    EmptyOutput,
    #[error("OCR output could not be parsed: {0}")]
    Parse(String),
}
