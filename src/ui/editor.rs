use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use chrono::Local;
use gtk4::gdk;
use gtk4::prelude::*;

use crate::error::AppError;
use crate::model::annotation::Tool;
use crate::model::document::Document;
use crate::ocr::selection::TextSelection;
use crate::render::render_document;
use crate::storage::{default_screenshot_dir, save_png_atomic};
use crate::ui::canvas::build_canvas;
use crate::ui::chrome;
use crate::ui::ocr_panel::OcrPanel;
use crate::ui::toolbar::{ToolbarCallbacks, build_toolbar};

fn save_annotated(document: &mut Document) -> Result<PathBuf, AppError> {
    let flattened = render_document(document.surface(), document.annotations())?;
    let directory = default_screenshot_dir().map_err(AppError::from)?;
    let path =
        save_png_atomic(&flattened, &directory, Local::now(), true).map_err(AppError::from)?;
    document.mark_saved();
    Ok(path)
}

fn flatten_png(document: &Document) -> Result<Vec<u8>, AppError> {
    let flattened = render_document(document.surface(), document.annotations())?;
    let mut png = Vec::new();
    flattened
        .write_to_png(&mut png)
        .map_err(|error| AppError::Other(anyhow::anyhow!(error.to_string())))?;
    Ok(png)
}

fn copy_document(document: &Document) -> Result<(), AppError> {
    let png = flatten_png(document)?;
    let bytes = gtk4::glib::Bytes::from_owned(png);
    let texture = gdk::Texture::from_bytes(&bytes)
        .map_err(|error| AppError::Other(anyhow::anyhow!(error.to_string())))?;
    let display = gdk::Display::default()
        .ok_or_else(|| AppError::Other(anyhow::anyhow!("no display available")))?;
    display.clipboard().set_texture(&texture);
    Ok(())
}

type RefreshCallback = Rc<dyn Fn()>;
type RefreshSlot = Rc<RefCell<Option<RefreshCallback>>>;

pub fn open_editor(app: &gtk4::Application, document: Document) {
    let window = gtk4::ApplicationWindow::new(app);
    window.add_css_class("snipdraft-window");
    window.set_title(Some("Snipdraft"));
    window.set_default_size(1100, 750);
    window.set_size_request(640, 480);
    window.set_titlebar(Some(&chrome::title_bar(&window, "Snipdraft")));

    let document = Rc::new(RefCell::new(document));
    let tool = Rc::new(Cell::new(Tool::Pen));
    let force_close = Rc::new(Cell::new(false));
    let refresh_slot: RefreshSlot = Rc::new(RefCell::new(None));
    let text_selection: Rc<RefCell<Option<TextSelection>>> = Rc::new(RefCell::new(None));
    let canvas_slot: Rc<RefCell<Option<gtk4::DrawingArea>>> = Rc::new(RefCell::new(None));
    let panel_slot: Rc<RefCell<Option<OcrPanel>>> = Rc::new(RefCell::new(None));

    let status_label = gtk4::Label::new(Some(&format!(
        "Saved original: {}",
        document.borrow().original_path().display()
    )));
    status_label.set_xalign(0.0);
    status_label.add_css_class("snipdraft-status");
    status_label.set_hexpand(true);
    status_label.set_ellipsize(gtk4::pango::EllipsizeMode::Middle);

    let on_change: Rc<dyn Fn()> = Rc::new({
        let refresh_slot = refresh_slot.clone();
        let canvas_slot = canvas_slot.clone();
        let panel_slot = panel_slot.clone();
        move || {
            if let Some(refresh) = refresh_slot.borrow().as_ref() {
                refresh();
            }
            if let Some(canvas) = canvas_slot.borrow().as_ref() {
                canvas.queue_draw();
            }
            if let Some(panel) = panel_slot.borrow().as_ref() {
                panel.sync_from_selection();
            }
        }
    });
    let canvas = build_canvas(
        document.clone(),
        tool.clone(),
        text_selection.clone(),
        on_change.clone(),
    );
    *canvas_slot.borrow_mut() = Some(canvas.clone());
    let panel = Rc::new(OcrPanel::new(text_selection.clone(), on_change.clone()));
    *panel_slot.borrow_mut() = Some((*panel).clone());

    let undo_callback: Rc<dyn Fn()> = Rc::new({
        let document = document.clone();
        let canvas = canvas.clone();
        let on_change = on_change.clone();
        move || {
            if document.borrow_mut().undo() {
                canvas.queue_draw();
                on_change();
            }
        }
    });
    let clear_callback: Rc<dyn Fn()> = Rc::new({
        let document = document.clone();
        let canvas = canvas.clone();
        let on_change = on_change.clone();
        move || {
            if document.borrow_mut().clear_annotations() {
                canvas.queue_draw();
                on_change();
            }
        }
    });
    let copy_callback: Rc<dyn Fn()> = Rc::new({
        let document = document.clone();
        let status_label = status_label.clone();
        move || {
            let result = copy_document(&document.borrow());
            match result {
                Ok(()) => status_label.set_text("Copied flattened image"),
                Err(error) => status_label.set_text(&format!("Copy failed: {error}")),
            }
        }
    });
    let save_callback: Rc<dyn Fn()> = Rc::new({
        let document = document.clone();
        let status_label = status_label.clone();
        let on_change = on_change.clone();
        move || {
            let mut document = document.borrow_mut();
            match save_annotated(&mut document) {
                Ok(path) => {
                    status_label.set_text(&format!("Saved annotated: {}", path.display()));
                    drop(document);
                    on_change();
                }
                Err(error) => {
                    status_label.set_text(&format!("Save failed: {error}"));
                }
            }
        }
    });
    let close_callback: Rc<dyn Fn()> = Rc::new({
        let window = window.clone();
        move || window.close()
    });
    let read_callback: Rc<dyn Fn()> = Rc::new({
        let document = document.clone();
        let panel = panel.clone();
        let status_label = status_label.clone();
        move || {
            panel.show_loading();
            let png = match flatten_png(&document.borrow()) {
                Ok(png) => png,
                Err(error) => {
                    panel.show_error(&format!("OCR couldn't run: {error}"));
                    status_label.set_text("Read Text failed");
                    return;
                }
            };
            let (sender, receiver) = async_channel::unbounded::<
                Result<Vec<crate::ocr::OcrLine>, crate::ocr::OcrError>,
            >();
            crate::runtime::spawn(async move {
                let result = crate::ocr::tesseract::Tesseract::new()
                    .recognize_png(png)
                    .await;
                let _ = sender.send(result).await;
            });
            let panel_for_result = panel.clone();
            let status_for_result = status_label.clone();
            let document_weak = Rc::downgrade(&document);
            gtk4::glib::spawn_future_local(async move {
                let Ok(result) = receiver.recv().await else {
                    return;
                };
                if document_weak.upgrade().is_none() {
                    return;
                }
                match result {
                    Ok(lines) if lines.is_empty() => {
                        panel_for_result.show_empty();
                        status_for_result.set_text("No text detected");
                    }
                    Ok(lines) => {
                        let count = lines.len();
                        panel_for_result.show_lines(lines);
                        status_for_result.set_text(&format!("Read {count} line(s)"));
                    }
                    Err(error) => {
                        panel_for_result.show_error(&format!("OCR couldn't run: {error}"));
                        status_for_result.set_text("Read Text failed");
                    }
                }
            });
        }
    });

    let new_callback: Rc<dyn Fn()> = Rc::new({
        let app = app.clone();
        move || {
            let app = app.clone();
            crate::app::capture_for_ui(&app, Rc::new(|_| {}));
        }
    });

    let (toolbar, handles) = build_toolbar(
        tool.clone(),
        ToolbarCallbacks {
            on_new: new_callback,
            on_undo: undo_callback.clone(),
            on_clear: clear_callback.clone(),
            on_read_text: read_callback.clone(),
            on_copy: copy_callback.clone(),
            on_save: save_callback.clone(),
            on_close: close_callback.clone(),
        },
    );

    let refresh: Rc<dyn Fn()> = Rc::new({
        let document = document.clone();
        let save = handles.save.clone();
        let undo = handles.undo.clone();
        let clear = handles.clear.clone();
        move || {
            let document = document.borrow();
            save.set_sensitive(document.is_dirty());
            undo.set_sensitive(document.can_undo());
            clear.set_sensitive(!document.annotations().is_empty());
        }
    });
    *refresh_slot.borrow_mut() = Some(refresh.clone());
    refresh();

    let keys = gtk4::EventControllerKey::new();
    {
        let undo_callback = undo_callback.clone();
        let save_callback = save_callback.clone();
        let text_selection = text_selection.clone();
        let on_change = on_change.clone();
        keys.connect_key_pressed(move |_controller, key, _keycode, state| {
            let control = state.contains(gdk::ModifierType::CONTROL_MASK);
            if control && key == gdk::Key::z {
                undo_callback();
                gtk4::glib::Propagation::Stop
            } else if control && key == gdk::Key::s {
                save_callback();
                gtk4::glib::Propagation::Stop
            } else if control && key == gdk::Key::a {
                let handled = {
                    let mut state = text_selection.borrow_mut();
                    if let Some(selection) = state.as_mut() {
                        selection.select_all();
                        true
                    } else {
                        false
                    }
                };
                if handled {
                    on_change();
                    gtk4::glib::Propagation::Stop
                } else {
                    gtk4::glib::Propagation::Proceed
                }
            } else if !control && key == gdk::Key::Escape {
                let handled = {
                    let mut state = text_selection.borrow_mut();
                    if let Some(selection) = state.as_mut() {
                        selection.clear();
                        true
                    } else {
                        false
                    }
                };
                if handled {
                    on_change();
                    gtk4::glib::Propagation::Stop
                } else {
                    gtk4::glib::Propagation::Proceed
                }
            } else {
                gtk4::glib::Propagation::Proceed
            }
        });
    }
    window.add_controller(keys);

    let canvas_overlay = gtk4::Overlay::new();
    canvas_overlay.set_hexpand(true);
    canvas_overlay.set_vexpand(true);
    canvas_overlay.add_css_class("editor-canvas");
    canvas_overlay.set_child(Some(&canvas));

    let panel_widget = panel.widget.clone();
    panel_widget.set_halign(gtk4::Align::Center);
    panel_widget.set_valign(gtk4::Align::End);
    panel_widget.set_margin_bottom(16);
    panel_widget.set_margin_start(12);
    panel_widget.set_margin_end(12);
    canvas_overlay.add_overlay(&panel_widget);

    let content = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    content.set_hexpand(true);
    content.set_vexpand(true);
    content.add_css_class("editor-content");
    content.append(&canvas_overlay);

    let footer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    footer.add_css_class("snipdraft-footer");
    footer.set_hexpand(true);
    footer.append(&status_label);

    let root_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    root_box.append(&toolbar);
    root_box.append(&content);
    root_box.append(&footer);
    window.set_child(Some(&root_box));

    {
        let document = document.clone();
        let status_label = status_label.clone();
        let force_close = force_close.clone();
        let window_for_close = window.clone();
        window.connect_close_request(move |_window| {
            if force_close.get() || !document.borrow().is_dirty() {
                return gtk4::glib::Propagation::Proceed;
            }
            let dialog = gtk4::AlertDialog::builder()
                .modal(true)
                .message("Save annotations before closing?")
                .detail("The original screenshot is already saved.")
                .buttons(["Save and Close", "Discard Annotations", "Cancel"])
                .cancel_button(2)
                .default_button(2)
                .build();
            let callback_window = window_for_close.clone();
            let callback_document = document.clone();
            let callback_status = status_label.clone();
            let callback_force_close = force_close.clone();
            dialog.choose(
                Some(&window_for_close),
                None::<&gtk4::gio::Cancellable>,
                move |result| match result {
                    Ok(0) => {
                        let mut document = callback_document.borrow_mut();
                        match save_annotated(&mut document) {
                            Ok(path) => {
                                drop(document);
                                callback_status
                                    .set_text(&format!("Saved annotated: {}", path.display()));
                                callback_force_close.set(true);
                                callback_window.close();
                            }
                            Err(error) => {
                                callback_status.set_text(&format!("Save failed: {error}"));
                            }
                        }
                    }
                    Ok(1) => {
                        callback_force_close.set(true);
                        callback_window.close();
                    }
                    _ => {}
                },
            );
            gtk4::glib::Propagation::Stop
        });
    }

    window.present();
    canvas.grab_focus();
}
