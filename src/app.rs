use std::path::PathBuf;
use std::sync::atomic::{AtomicI32, Ordering};

use chrono::Local;
use gtk4::prelude::*;

use crate::capture::{CaptureError, CapturePort, CaptureResult, capture_region};
use crate::error::AppError;
use crate::model::document::Document;
use crate::session::{SessionBackend, SystemEnvironment, detect_session};
use crate::storage::{StorageError, default_screenshot_dir, save_png_atomic};

pub const APPLICATION_ID: &str = "io.github.kristianism.Snipdraft";
static LAST_EXIT_CODE: AtomicI32 = AtomicI32::new(0);

fn set_exit_code(code: i32) {
    LAST_EXIT_CODE.store(code, Ordering::SeqCst);
}

impl From<CaptureError> for AppError {
    fn from(error: CaptureError) -> Self {
        match error {
            CaptureError::Cancelled => Self::Cancelled,
            other => Self::CaptureUnavailable(other.to_string()),
        }
    }
}

pub fn dispatch_capture<P, F>(port: &P, mut on_success: F) -> Result<CaptureResult, AppError>
where
    P: CapturePort,
    F: FnMut(&CaptureResult) -> Result<(), AppError>,
{
    let result = port.capture_region().map_err(AppError::from)?;
    on_success(&result)?;
    Ok(result)
}

pub fn capture_region_with_system_backend() -> Result<CaptureResult, AppError> {
    let backend = detect_session(&SystemEnvironment)
        .map_err(|error| AppError::CaptureUnavailable(error.to_string()))?;
    capture_region(backend).map_err(AppError::from)
}

impl From<StorageError> for AppError {
    fn from(error: StorageError) -> Self {
        Self::Storage(format!(
            "Could not save the capture. No screenshot file was created. {error}"
        ))
    }
}

pub fn autosave_and_open_editor<S, O>(
    surface: cairo::ImageSurface,
    save: S,
    open_editor: O,
) -> Result<Document, AppError>
where
    S: FnOnce(&cairo::ImageSurface) -> Result<PathBuf, StorageError>,
    O: FnOnce(&Document),
{
    let path = save(&surface).map_err(AppError::from)?;
    let document = Document::new(surface, path);
    open_editor(&document);
    Ok(document)
}

pub fn autosave_capture<S>(surface: cairo::ImageSurface, save: S) -> Result<Document, AppError>
where
    S: FnOnce(&cairo::ImageSurface) -> Result<PathBuf, StorageError>,
{
    autosave_and_open_editor(surface, save, |_document| {})
}

pub fn capture_autosave_with_system_backend() -> Result<Document, AppError> {
    let result = capture_region_with_system_backend()?;
    let directory = default_screenshot_dir().map_err(AppError::from)?;
    autosave_capture(result.surface, |surface| {
        save_png_atomic(surface, &directory, Local::now(), false)
    })
}

fn open_after_autosave(app: &gtk4::Application, surface: cairo::ImageSurface) {
    let directory = match default_screenshot_dir() {
        Ok(directory) => directory,
        Err(error) => {
            eprintln!("{error}");
            set_exit_code(1);
            return;
        }
    };
    match autosave_capture(surface, |surface| {
        save_png_atomic(surface, &directory, Local::now(), false)
    }) {
        Ok(document) => crate::ui::editor::open_editor(app, document),
        Err(error) => {
            eprintln!("{error}");
            set_exit_code(1);
        }
    }
}

fn start_capture(app: &gtk4::Application) {
    let backend = match detect_session(&SystemEnvironment) {
        Ok(backend) => backend,
        Err(error) => {
            eprintln!("capture backend unavailable: {error}");
            set_exit_code(3);
            return;
        }
    };
    match backend {
        SessionBackend::X11 => {
            let root = match crate::capture::x11::capture_root() {
                Ok(root) => root,
                Err(error) => {
                    eprintln!("capture failed: {error}");
                    set_exit_code(3);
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
                            set_exit_code(3);
                            return;
                        }
                    };
                    open_after_autosave(&app_for_selection, cropped);
                },
                || set_exit_code(2),
            );
        }
        SessionBackend::Portal => match capture_region(SessionBackend::Portal) {
            Ok(result) => open_after_autosave(app, result.surface),
            Err(CaptureError::Cancelled) => set_exit_code(2),
            Err(error) => {
                eprintln!("capture failed: {error}");
                set_exit_code(3);
            }
        },
    }
}

pub fn run_gtk() -> i32 {
    set_exit_code(0);
    if let Err(error) = detect_session(&SystemEnvironment) {
        eprintln!("capture backend unavailable: {error}");
        return 3;
    }
    let app = gtk4::Application::builder()
        .application_id(APPLICATION_ID)
        .flags(gtk4::gio::ApplicationFlags::HANDLES_COMMAND_LINE)
        .build();
    app.connect_startup(|_| {
        if std::path::Path::new("assets/icons").is_dir()
            && let Some(display) = gtk4::gdk::Display::default()
        {
            gtk4::IconTheme::for_display(&display).add_search_path("assets/icons");
        }
    });
    app.connect_command_line(|app, command_line| {
        let args = command_line.arguments();
        match crate::cli::parse_args(args) {
            Ok(crate::cli::Command::CaptureRegion) => {
                start_capture(app);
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
                gtk4::glib::ExitCode::from(error.exit_code() as u8)
            }
        }
    });
    let _ = app.run();
    LAST_EXIT_CODE.load(Ordering::SeqCst)
}
