//! Application lifecycle, capture orchestration, and autosave handoff.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicI32, Ordering};

use chrono::Local;
use gtk4::prelude::*;

use crate::capture::{CaptureError, CapturePort, CaptureResult, capture_region};
use crate::error::{AppError, EXIT_CANCELLED, EXIT_CAPTURE, EXIT_FAILURE, EXIT_SUCCESS};
use crate::model::document::Document;
use crate::session::{SessionBackend, SystemEnvironment, detect_session};
use crate::storage::{StorageError, default_screenshot_dir, save_png_atomic};

/// Reverse-DNS application identifier shared by GTK and desktop metadata.
pub const APPLICATION_ID: &str = "io.github.kristianism.Snipdraft";
static LAST_EXIT_CODE: AtomicI32 = AtomicI32::new(0);

fn set_exit_code(code: i32) {
    LAST_EXIT_CODE.store(code, Ordering::SeqCst);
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

fn start_capture(app: &gtk4::Application) {
    let backend = match detect_session(&SystemEnvironment) {
        Ok(backend) => backend,
        Err(error) => {
            eprintln!("capture backend unavailable: {error}");
            set_exit_code(EXIT_CAPTURE);
            return;
        }
    };
    match backend {
        SessionBackend::X11 => {
            let root = match crate::capture::x11::capture_root() {
                Ok(root) => root,
                Err(error) => {
                    eprintln!("capture failed: {error}");
                    set_exit_code(EXIT_CAPTURE);
                    return;
                }
            };
            let app_for_selection = app.clone();
            crate::ui::selection::start_selection(
                app,
                root,
                move |root, rect| {
                    let cropped = match crate::render::crop_surface(&root, rect) {
                        Ok(cropped) => cropped,
                        Err(error) => {
                            eprintln!("capture failed: {error}");
                            set_exit_code(EXIT_CAPTURE);
                            return;
                        }
                    };
                    if let Err(error) = open_after_autosave(&app_for_selection, cropped) {
                        eprintln!("{error}");
                        set_exit_code(EXIT_FAILURE);
                    }
                },
                || set_exit_code(EXIT_CANCELLED),
            );
        }
        SessionBackend::Portal => match capture_region(SessionBackend::Portal) {
            Ok(result) => {
                if let Err(error) = open_after_autosave(app, result.surface) {
                    eprintln!("{error}");
                    set_exit_code(EXIT_FAILURE);
                }
            }
            Err(CaptureError::Cancelled) => set_exit_code(EXIT_CANCELLED),
            Err(error) => {
                eprintln!("capture failed: {error}");
                set_exit_code(EXIT_CAPTURE);
            }
        },
    }
}

pub(crate) fn capture_for_ui<F>(app: &gtk4::Application, on_done: F)
where
    F: Fn(bool) + 'static,
{
    let on_done: Rc<dyn Fn(bool)> = Rc::new(on_done);
    let backend = match detect_session(&SystemEnvironment) {
        Ok(backend) => backend,
        Err(error) => {
            eprintln!("capture backend unavailable: {error}");
            on_done(false);
            return;
        }
    };
    match backend {
        SessionBackend::X11 => {
            let root = match crate::capture::x11::capture_root() {
                Ok(root) => root,
                Err(error) => {
                    eprintln!("capture failed: {error}");
                    on_done(false);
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
                    let cropped = match crate::render::crop_surface(&root, rect) {
                        Ok(cropped) => cropped,
                        Err(error) => {
                            eprintln!("capture failed: {error}");
                            done_for_selection(false);
                            return;
                        }
                    };
                    match open_after_autosave(&app_for_selection, cropped) {
                        Ok(()) => done_for_selection(true),
                        Err(error) => {
                            eprintln!("{error}");
                            done_for_selection(false);
                        }
                    }
                },
                move || done_for_cancel(false),
            );
        }
        SessionBackend::Portal => match capture_region(SessionBackend::Portal) {
            Ok(result) => match open_after_autosave(app, result.surface) {
                Ok(()) => on_done(true),
                Err(error) => {
                    eprintln!("{error}");
                    on_done(false);
                }
            },
            Err(CaptureError::Cancelled) => on_done(false),
            Err(error) => {
                eprintln!("capture failed: {error}");
                on_done(false);
            }
        },
    }
}

pub(crate) fn schedule_capture_for_ui<F>(app: &gtk4::Application, on_done: F)
where
    F: Fn(bool) + 'static,
{
    let app = app.clone();
    gtk4::glib::timeout_add_local_once(std::time::Duration::from_millis(80), move || {
        capture_for_ui(&app, on_done);
    });
}

/// Runs the GTK application loop and returns its process exit code.
///
/// The argument parser and capture commands are handled through the application
/// command line. A missing capture backend returns exit code 3 before presenting
/// any window.
pub fn run_gtk() -> i32 {
    set_exit_code(EXIT_SUCCESS);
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
    app.connect_command_line(|app, command_line| {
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
                        capture_for_ui(app, |_| {});
                    } else {
                        let hidden_for_done = hidden_home.clone();
                        schedule_capture_for_ui(app, move |success| {
                            for window in &hidden_for_done {
                                if success {
                                    window.close();
                                } else {
                                    window.set_visible(true);
                                    window.present();
                                }
                            }
                        });
                    }
                } else {
                    start_capture(app);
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
                set_exit_code(error.exit_code());
                gtk4::glib::ExitCode::try_from(error.exit_code())
                    .unwrap_or(gtk4::glib::ExitCode::FAILURE)
            }
        }
    });
    let _ = app.run();
    LAST_EXIT_CODE.load(Ordering::SeqCst)
}
