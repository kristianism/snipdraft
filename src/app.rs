//! Application lifecycle, capture orchestration, and autosave handoff.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use chrono::Local;
use gtk4::prelude::*;

use crate::capture::{CaptureError, CapturePort, CaptureResult};
use crate::error::{AppError, EXIT_CANCELLED, EXIT_CAPTURE, EXIT_FAILURE, EXIT_SUCCESS};
use crate::model::document::Document;
use crate::session::{SessionBackend, SystemEnvironment, detect_session};
use crate::storage::{StorageError, default_screenshot_dir, save_png_atomic};

/// Reverse-DNS application identifier shared by GTK and desktop metadata.
pub const APPLICATION_ID: &str = "io.github.kristianism.Snipdraft";

/// Wait for compositor window-hide animations before capturing the root.
const CAPTURE_READY_DELAY: Duration = Duration::from_millis(250);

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
    run_ocr: bool,
) -> Result<(), AppError> {
    let directory = default_screenshot_dir()?;
    let document = autosave_capture(surface, |surface| {
        save_png_atomic(surface, &directory, Local::now(), false)
    })?;
    crate::ui::editor::open_editor(app, document, run_ocr);
    Ok(())
}

fn open_surface_and_classify(
    app: &gtk4::Application,
    surface: cairo::ImageSurface,
    run_ocr: bool,
) -> CaptureOutcome {
    match open_after_autosave(app, surface, run_ocr) {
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
    let (root, scale_mode) = match backend {
        SessionBackend::X11 => {
            let root = match crate::capture::x11::capture_root() {
                Ok(root) => root,
                Err(error) => {
                    eprintln!("capture failed: {error}");
                    on_done(CaptureOutcome::CaptureFailed);
                    return;
                }
            };
            (
                root,
                crate::ui::selection::SelectionScaleMode::MonitorScaleFactor,
            )
        }
        SessionBackend::Portal => {
            let root = match crate::runtime::block_on(crate::capture::wayland::capture_screen()) {
                Ok(root) => root,
                Err(CaptureError::Cancelled) => {
                    on_done(CaptureOutcome::Cancelled);
                    return;
                }
                Err(error) => {
                    eprintln!("capture failed: {error}");
                    on_done(CaptureOutcome::CaptureFailed);
                    return;
                }
            };
            (
                root,
                crate::ui::selection::SelectionScaleMode::FitRootToLogicalMonitors,
            )
        }
    };
    let app_for_selection = app.clone();
    let done_for_selection = Rc::clone(&on_done);
    let done_for_cancel = on_done;
    crate::ui::selection::start_selection(
        app,
        root,
        scale_mode,
        move |root, rect, mode| {
            let outcome = match crate::render::crop_surface(&root, rect) {
                Ok(cropped) => {
                    open_surface_and_classify(&app_for_selection, cropped, mode.runs_ocr())
                }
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

fn schedule_capture_flow<F>(app: &gtk4::Application, on_done: F)
where
    F: Fn(CaptureOutcome) + 'static,
{
    // Cinnamon compositor window hide animations take a few frames; wait
    // before reading the X11 root so a hidden Snipdraft window cannot be
    // captured as a fading ghost, and hold the GApplication so a fresh
    // shortcut launch stays alive until the selection overlay exists.
    let hidden = RefCell::new(hide_capture_windows(app));
    let hold = RefCell::new(Some(app.hold()));
    let app_for_capture = app.clone();
    gtk4::glib::timeout_add_local_once(CAPTURE_READY_DELAY, move || {
        let app = app_for_capture;
        run_capture_flow(&app, move |outcome| {
            let windows = std::mem::take(&mut *hidden.borrow_mut());
            restore_capture_windows(windows, outcome);
            on_done(outcome);
            let _ = hold.borrow_mut().take();
        });
    });
}

fn hide_capture_windows(app: &gtk4::Application) -> Vec<gtk4::Window> {
    let mut hidden = Vec::new();
    for window in app.windows() {
        if window.has_css_class("snipdraft-window") && window.is_visible() {
            window.set_opacity(0.0);
            window.set_visible(false);
            hidden.push(window);
        }
    }
    hidden
}

fn restore_capture_windows(windows: Vec<gtk4::Window>, outcome: CaptureOutcome) {
    for window in windows {
        if outcome.succeeded() && window.has_css_class("snipdraft-home") {
            window.close();
            continue;
        }
        window.set_opacity(1.0);
        window.set_visible(true);
        if !outcome.succeeded() {
            window.present();
        }
    }
}

pub(crate) fn capture_for_ui<F>(app: &gtk4::Application, on_done: F)
where
    F: Fn(bool) + 'static,
{
    schedule_capture_flow(app, move |outcome| on_done(outcome.succeeded()));
}

/// Launch mode for the GTK application process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LaunchMode {
    /// Single-instance idle application window.
    Application,
    /// Independent region-capture process that reports its own exit status.
    CaptureRegion,
}

fn launch_flags(mode: LaunchMode) -> gtk4::gio::ApplicationFlags {
    let flags = gtk4::gio::ApplicationFlags::HANDLES_COMMAND_LINE;
    match mode {
        LaunchMode::Application => flags,
        LaunchMode::CaptureRegion => flags | gtk4::gio::ApplicationFlags::NON_UNIQUE,
    }
}

/// Runs the GTK application loop for the idle application window and returns its exit code.
///
/// The argument parser and capture commands are handled through the application
/// command line. A missing capture backend returns exit code 3 before presenting
/// any window.
#[must_use]
pub fn run_gtk() -> i32 {
    run_application(LaunchMode::Application)
}

/// Runs an independent capture process and returns its contract exit code.
///
/// Capture launches are non-unique so a running idle window cannot absorb the
/// command and report success before the selection is cancelled or saved.
#[must_use]
pub fn run_capture() -> i32 {
    run_application(LaunchMode::CaptureRegion)
}

#[must_use]
fn run_application(mode: LaunchMode) -> i32 {
    let exit_state = ExitState::new();
    if let Err(error) = detect_session(&SystemEnvironment) {
        eprintln!("capture backend unavailable: {error}");
        return EXIT_CAPTURE;
    }
    let app = gtk4::Application::builder()
        .application_id(APPLICATION_ID)
        .flags(launch_flags(mode))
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
                let exit_state = exit_state_for_command_line.clone();
                schedule_capture_flow(app, move |outcome| {
                    exit_state.set(outcome.exit_code());
                });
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

    #[test]
    fn capture_ready_delay_allows_compositor_window_hide() {
        assert!(CAPTURE_READY_DELAY >= Duration::from_millis(200));
    }

    #[test]
    fn capture_launch_is_non_unique_while_application_is_single_instance() {
        let capture = launch_flags(LaunchMode::CaptureRegion);
        assert!(capture.contains(gtk4::gio::ApplicationFlags::HANDLES_COMMAND_LINE));
        assert!(capture.contains(gtk4::gio::ApplicationFlags::NON_UNIQUE));
        let application = launch_flags(LaunchMode::Application);
        assert!(application.contains(gtk4::gio::ApplicationFlags::HANDLES_COMMAND_LINE));
        assert!(!application.contains(gtk4::gio::ApplicationFlags::NON_UNIQUE));
    }
}
