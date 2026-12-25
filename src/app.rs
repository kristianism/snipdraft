//! Application lifecycle, capture orchestration, and autosave handoff.

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use chrono::Local;
use gtk4::prelude::*;

use crate::capture::{CaptureError, CapturePort, CaptureResult, capture_region};
use crate::error::{AppError, EXIT_CANCELLED, EXIT_CAPTURE, EXIT_FAILURE, EXIT_SUCCESS};
use crate::model::document::Document;
use crate::session::{SessionBackend, SystemEnvironment, detect_session};
use crate::storage::{StorageError, default_screenshot_dir, save_png_atomic};

/// Reverse-DNS application identifier shared by GTK and desktop metadata.
pub const APPLICATION_ID: &str = "io.github.kristianism.Snipdraft";

/// Explicit per-run exit state shared with GTK callbacks.
#[derive(Clone)]
struct ExitState {
    code: Rc<Cell<i32>>,
}

impl ExitState {
    fn new() -> Self {
        Self {
            code: Rc::new(Cell::new(EXIT_SUCCESS)),
        }
    }

    fn set(&self, code: i32) {
        self.code.set(code);
    }

    #[must_use]
    fn get(&self) -> i32 {
        self.code.get()
    }
}

/// Result of one capture flow, carrying both UI success and CLI exit semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CaptureOutcome {
    /// Capture was saved and the editor opened.
    Captured,
    /// User cancelled selection or the portal dialog.
    Cancelled,
    /// Backend detection, capture, or crop failed.
    CaptureFailed,
    /// Original autosave or editor opening failed.
    SaveFailed,
}

impl CaptureOutcome {
    #[must_use]
    pub(crate) fn succeeded(self) -> bool {
        matches!(self, Self::Captured)
    }

    #[must_use]
    pub(crate) fn exit_code(self) -> i32 {
        match self {
            Self::Captured => EXIT_SUCCESS,
            Self::Cancelled => EXIT_CANCELLED,
            Self::CaptureFailed => EXIT_CAPTURE,
            Self::SaveFailed => EXIT_FAILURE,
        }
    }
}

/// Captures one region through a capture port and forwards success to a handler.
///
/// # Errors
///
/// Returns [`AppError::Cancelled`] when the capture is cancelled, or a capture
/// failure when the port or the success handler fails.
pub fn dispatch_capture<P, F>(port: &P, mut on_success: F) -> Result<CaptureResult, AppError>
where
    P: CapturePort,
    F: FnMut(&CaptureResult) -> Result<(), AppError>,
{
    let result = port.capture_region()?;
    on_success(&result)?;
    Ok(result)
}

/// Saves a captured surface atomically, then constructs a document and opens the editor.
///
/// # Errors
///
/// Returns a storage error when the original capture cannot be saved; the editor
/// callback is not invoked in that case.
pub fn autosave_and_open_editor<S, O>(
    surface: cairo::ImageSurface,
    save: S,
    open_editor: O,
) -> Result<Document, AppError>
where
    S: FnOnce(&cairo::ImageSurface) -> Result<PathBuf, StorageError>,
    O: FnOnce(&Document),
{
    let path = save(&surface)?;
    let document = Document::new(surface, path);
    open_editor(&document);
    Ok(document)
}

pub(crate) fn autosave_capture<S>(
    surface: cairo::ImageSurface,
    save: S,
) -> Result<Document, AppError>
where
    S: FnOnce(&cairo::ImageSurface) -> Result<PathBuf, StorageError>,
{
    autosave_and_open_editor(surface, save, |_document| {})
}

fn open_after_autosave(
    app: &gtk4::Application,
    surface: cairo::ImageSurface,
) -> Result<(), AppError> {
    let directory = default_screenshot_dir()?;
    let document = autosave_capture(surface, |surface| {
        save_png_atomic(surface, &directory, Local::now(), false)
    })?;
    crate::ui::editor::open_editor(app, document);
    Ok(())
}

fn open_surface_and_classify(
    app: &gtk4::Application,
    surface: cairo::ImageSurface,
) -> CaptureOutcome {
    match open_after_autosave(app, surface) {
        Ok(()) => CaptureOutcome::Captured,
        Err(error) => {
            eprintln!("{error}");
            CaptureOutcome::SaveFailed
        }
    }
}

/// Shared capture pipeline used by both CLI capture and UI capture callbacks.
pub(crate) fn run_capture_flow<F>(app: &gtk4::Application, on_done: F)
where
    F: Fn(CaptureOutcome) + 'static,
{
    let on_done: Rc<dyn Fn(CaptureOutcome)> = Rc::new(on_done);
    let backend = match detect_session(&SystemEnvironment) {
        Ok(backend) => backend,
        Err(error) => {
            eprintln!("capture backend unavailable: {error}");
            on_done(CaptureOutcome::CaptureFailed);
            return;
        }
    };
    match backend {
        SessionBackend::X11 => {
            let root = match crate::capture::x11::capture_root() {
                Ok(root) => root,
                Err(error) => {
                    eprintln!("capture failed: {error}");
                    on_done(CaptureOutcome::CaptureFailed);
                    return;
                }
            };
            let app_for_selection = app.clone();
            let done_for_selection = Rc::clone(&on_done);
            let done_for_cancel = on_done;
            crate::ui::selection::start_selection(
                app,
                root,
                move |root, rect| {
                    let outcome = match crate::render::crop_surface(&root, rect) {
                        Ok(cropped) => open_surface_and_classify(&app_for_selection, cropped),
                        Err(error) => {
                            eprintln!("capture failed: {error}");
                            CaptureOutcome::CaptureFailed
                        }
                    };
                    done_for_selection(outcome);
                },
                move || done_for_cancel(CaptureOutcome::Cancelled),
            );
        }
        SessionBackend::Portal => {
            let outcome = match capture_region(SessionBackend::Portal) {
                Ok(result) => open_surface_and_classify(app, result.surface),
                Err(CaptureError::Cancelled) => CaptureOutcome::Cancelled,
                Err(error) => {
                    eprintln!("capture failed: {error}");
                    CaptureOutcome::CaptureFailed
                }
            };
            on_done(outcome);
        }
    }
}

fn schedule_capture_flow<F>(app: &gtk4::Application, on_done: F)
where
    F: Fn(CaptureOutcome) + 'static,
{
    let app = app.clone();
    gtk4::glib::timeout_add_local_once(std::time::Duration::from_millis(80), move || {
        run_capture_flow(&app, on_done);
    });
}

pub(crate) fn capture_for_ui<F>(app: &gtk4::Application, on_done: F)
where
    F: Fn(bool) + 'static,
{
    run_capture_flow(app, move |outcome| on_done(outcome.succeeded()));
}

pub(crate) fn schedule_capture_for_ui<F>(app: &gtk4::Application, on_done: F)
where
    F: Fn(bool) + 'static,
{
    schedule_capture_flow(app, move |outcome| on_done(outcome.succeeded()));
}

/// Runs the GTK application loop and returns its process exit code.
///
/// The argument parser and capture commands are handled through the application
/// command line. A missing capture backend returns exit code 3 before presenting
/// any window.
#[must_use]
pub fn run_gtk() -> i32 {
    let exit_state = ExitState::new();
    if let Err(error) = detect_session(&SystemEnvironment) {
        eprintln!("capture backend unavailable: {error}");
        return EXIT_CAPTURE;
    }
    let app = gtk4::Application::builder()
        .application_id(APPLICATION_ID)
        .flags(gtk4::gio::ApplicationFlags::HANDLES_COMMAND_LINE)
        .build();
    app.connect_startup(|_| {
        if let Some(display) = gtk4::gdk::Display::default() {
            crate::ui::theme::install(&display);
            if std::path::Path::new("assets/icons").is_dir() {
                gtk4::IconTheme::for_display(&display).add_search_path("assets/icons");
            }
        }
    });
    let exit_state_for_command_line = exit_state.clone();
    app.connect_command_line(move |app, command_line| {
        let args = command_line.arguments();
        match crate::cli::parse_args(args) {
            Ok(crate::cli::Command::Application) => {
                crate::ui::home::open_home(app);
                gtk4::glib::ExitCode::SUCCESS
            }
            Ok(crate::cli::Command::CaptureRegion) => {
                let had_windows = !app.windows().is_empty();
                if had_windows {
                    let hidden_home = crate::ui::home::hide_home_windows(app);
                    if hidden_home.is_empty() {
                        let exit_state = exit_state_for_command_line.clone();
                        run_capture_flow(app, move |outcome| {
                            exit_state.set(outcome.exit_code());
                        });
                    } else {
                        let hidden_for_done = hidden_home.clone();
                        let exit_state = exit_state_for_command_line.clone();
                        schedule_capture_flow(app, move |outcome| {
                            exit_state.set(outcome.exit_code());
                            for window in &hidden_for_done {
                                if outcome.succeeded() {
                                    window.close();
                                } else {
                                    window.set_visible(true);
                                    window.present();
                                }
                            }
                        });
                    }
                } else {
                    let exit_state = exit_state_for_command_line.clone();
                    run_capture_flow(app, move |outcome| {
                        exit_state.set(outcome.exit_code());
                    });
                }
                gtk4::glib::ExitCode::SUCCESS
            }
            Ok(crate::cli::Command::Version) => {
                println!("snipdraft {}", env!("CARGO_PKG_VERSION"));
                gtk4::glib::ExitCode::SUCCESS
            }
            Ok(crate::cli::Command::Help(text)) => {
                print!("{text}");
                gtk4::glib::ExitCode::SUCCESS
            }
            Err(error) => {
                if error.shows_error() {
                    eprintln!("{error}");
                }
                exit_state_for_command_line.set(error.exit_code());
                gtk4::glib::ExitCode::try_from(error.exit_code())
                    .unwrap_or(gtk4::glib::ExitCode::FAILURE)
            }
        }
    });
    let _ = app.run();
    exit_state.get()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_outcomes_map_to_contract_exit_codes_and_success() {
        assert!(CaptureOutcome::Captured.succeeded());
        assert_eq!(CaptureOutcome::Captured.exit_code(), EXIT_SUCCESS);
        assert!(!CaptureOutcome::Cancelled.succeeded());
        assert_eq!(CaptureOutcome::Cancelled.exit_code(), EXIT_CANCELLED);
        assert!(!CaptureOutcome::CaptureFailed.succeeded());
        assert_eq!(CaptureOutcome::CaptureFailed.exit_code(), EXIT_CAPTURE);
        assert!(!CaptureOutcome::SaveFailed.succeeded());
        assert_eq!(CaptureOutcome::SaveFailed.exit_code(), EXIT_FAILURE);
    }

    #[test]
    fn exit_state_is_explicit_local_shared_state() {
        let state = ExitState::new();
        assert_eq!(state.get(), EXIT_SUCCESS);
        let other = state.clone();
        other.set(EXIT_CAPTURE);
        assert_eq!(state.get(), EXIT_CAPTURE);
    }
}
