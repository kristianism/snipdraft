use gtk4::gdk;
use gtk4::prelude::*;

use crate::ui::canvas::build_canvas;
use crate::ui::chrome;
use crate::ui::controller::EditorController;
use crate::ui::ocr_panel::OcrPanel;
use crate::ui::toolbar::{ToolbarCallbacks, build_toolbar};

fn save_document(controller: &EditorController, status_label: &gtk4::Label) -> bool {
    match controller.save_annotated() {
        Ok(path) => {
            status_label.set_text(&format!("Saved annotated: {}", path.display()));
            controller.notify_changed();
            true
        }
        Err(error) => {
            status_label.set_text(&format!("Save failed: {error}"));
            false
        }
    }
}

fn read_text(controller: &EditorController, panel: OcrPanel, status_label: gtk4::Label) {
    let generation = controller.begin_ocr_request();
    panel.show_loading();
    let png = match controller.flatten_png() {
        Ok(png) => match crate::ocr::preprocess::prepare_png_for_ocr(&png) {
            Ok(png) => png,
            Err(error) => {
                panel.show_error(&format!("OCR couldn't run: {error}"));
                status_label.set_text("Read Text failed");
                return;
            }
        },
        Err(error) => {
            panel.show_error(&format!("OCR couldn't run: {error}"));
            status_label.set_text("Read Text failed");
            return;
        }
    };
    let (sender, receiver) =
        async_channel::unbounded::<(u64, Result<Vec<crate::ocr::OcrLine>, crate::ocr::OcrError>)>();
    let task = crate::runtime::spawn(async move {
        let result = crate::ocr::tesseract::Tesseract::new()
            .recognize_png(png)
            .await;
        let _ = sender.send((generation, result)).await;
    });
    controller.set_ocr_task(task);
    let weak_controller = controller.downgrade();
    let panel_for_result = panel;
    let status_for_result = status_label;
    gtk4::glib::spawn_future_local(async move {
        let Ok((result_generation, result)) = receiver.recv().await else {
            return;
        };
        let Some(controller) = weak_controller.upgrade() else {
            return;
        };
        if !controller.is_current_ocr_request(result_generation) {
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

pub(crate) fn open_editor(
    app: &gtk4::Application,
    document: crate::model::document::Document,
    run_ocr: bool,
) {
    let window = gtk4::ApplicationWindow::new(app);
    window.add_css_class("snipdraft-window");
    window.set_title(Some("Snipdraft"));
    window.set_default_size(1100, 750);
    window.set_size_request(640, 480);
    window.set_titlebar(Some(&chrome::title_bar(&window, "Snipdraft")));

    let controller = EditorController::new(document);
    let status_label = gtk4::Label::new(Some(&format!(
        "Saved original: {}",
        controller.original_path_display()
    )));
    status_label.set_xalign(0.0);
    status_label.add_css_class("snipdraft-status");
    status_label.set_hexpand(true);
    status_label.set_ellipsize(gtk4::pango::EllipsizeMode::Middle);

    let canvas = build_canvas(&controller);
    controller.set_canvas(canvas.clone());
    let panel = OcrPanel::new(&controller);
    controller.set_panel(panel.clone());

    let (toolbar, handles) = build_toolbar(
        &controller,
        ToolbarCallbacks {
            on_new: Box::new({
                let app = app.clone();
                move || {
                    let app = app.clone();
                    crate::app::capture_for_ui(&app, |_| {});
                }
            }),
            on_undo: Box::new({
                let controller = controller.clone();
                move || {
                    if controller.undo() {
                        controller.notify_changed();
                    }
                }
            }),
            on_clear: Box::new({
                let controller = controller.clone();
                move || {
                    if controller.clear_annotations() {
                        controller.notify_changed();
                    }
                }
            }),
            on_read_text: Box::new({
                let controller = controller.clone();
                let panel = panel.clone();
                let status_label = status_label.clone();
                move || read_text(&controller, panel.clone(), status_label.clone())
            }),
            on_copy: Box::new({
                let controller = controller.clone();
                let status_label = status_label.clone();
                move || match controller.copy_flattened() {
                    Ok(()) => status_label.set_text("Copied flattened image"),
                    Err(error) => status_label.set_text(&format!("Copy failed: {error}")),
                }
            }),
            on_save: Box::new({
                let controller = controller.clone();
                let status_label = status_label.clone();
                move || {
                    save_document(&controller, &status_label);
                }
            }),
            on_close: Box::new({
                let window = window.clone();
                move || window.close()
            }),
        },
    );

    controller.set_refresh({
        let controller = controller.clone();
        let save = handles.save.clone();
        let undo = handles.undo.clone();
        let clear = handles.clear.clone();
        move || {
            save.set_sensitive(controller.is_dirty());
            undo.set_sensitive(controller.can_undo());
            clear.set_sensitive(controller.annotation_count() > 0);
        }
    });
    controller.notify_changed();

    let keys = gtk4::EventControllerKey::new();
    {
        let controller = controller.clone();
        let status_label = status_label.clone();
        keys.connect_key_pressed(move |_controller, key, _keycode, state| {
            let control_only = state.contains(gdk::ModifierType::CONTROL_MASK)
                && !state.contains(gdk::ModifierType::ALT_MASK)
                && !state.contains(gdk::ModifierType::SUPER_MASK);
            let lower = key.to_lower();
            if control_only && lower == gdk::Key::z {
                if controller.undo() {
                    controller.notify_changed();
                }
                gtk4::glib::Propagation::Stop
            } else if control_only && lower == gdk::Key::s {
                if controller.is_dirty() {
                    save_document(&controller, &status_label);
                }
                gtk4::glib::Propagation::Stop
            } else if control_only && lower == gdk::Key::a {
                let selection_handled = controller.with_text_selection_mut(|state| {
                    let Some(selection) = state else {
                        return false;
                    };
                    selection.select_all();
                    true
                });
                if selection_handled {
                    controller.notify_changed();
                    gtk4::glib::Propagation::Stop
                } else {
                    gtk4::glib::Propagation::Proceed
                }
            } else if !state.contains(gdk::ModifierType::CONTROL_MASK)
                && !state.contains(gdk::ModifierType::ALT_MASK)
                && !state.contains(gdk::ModifierType::SUPER_MASK)
                && key == gdk::Key::Escape
            {
                let selection_handled = controller.with_text_selection_mut(|state| {
                    let Some(selection) = state else {
                        return false;
                    };
                    selection.clear();
                    true
                });
                if selection_handled {
                    controller.notify_changed();
                    gtk4::glib::Propagation::Stop
                } else {
                    gtk4::glib::Propagation::Proceed
                }
            } else {
                gtk4::glib::Propagation::Proceed
            }
        })
    };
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
        let controller = controller.clone();
        let status_label = status_label.clone();
        let window_for_close = window.clone();
        window.connect_close_request(move |_window| {
            if controller.force_close() || !controller.is_dirty() {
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
            let callback_controller = controller.clone();
            let callback_status = status_label.clone();
            dialog.choose(
                Some(&window_for_close),
                None::<&gtk4::gio::Cancellable>,
                move |result| match result {
                    Ok(0) => {
                        if save_document(&callback_controller, &callback_status) {
                            callback_controller.set_force_close(true);
                            callback_window.close();
                        }
                    }
                    Ok(1) => {
                        callback_controller.set_force_close(true);
                        callback_window.close();
                    }
                    _ => {}
                },
            );
            gtk4::glib::Propagation::Stop
        })
    };

    {
        let weak = controller.downgrade();
        window.connect_destroy(move |_| {
            if let Some(controller) = weak.upgrade() {
                controller.detach();
            }
        });
    };

    window.present();
    canvas.grab_focus();
    if run_ocr {
        read_text(&controller, panel, status_label);
    }
}
