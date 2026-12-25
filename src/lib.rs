//! Local-only Linux screenshot capture, annotation, local OCR, and storage.
//!
//! The public modules expose deterministic domain types and the capture,
//! rendering, storage, OCR, and session boundaries used by the GTK frontend and
//! integration tests. The GTK widget implementation is crate-internal.

#![warn(missing_docs)]

pub mod app;
pub mod capture;
pub mod cli;
pub mod error;
pub mod model;
pub mod ocr;
pub mod render;
pub mod runtime;
pub mod session;
pub mod storage;
mod ui;
