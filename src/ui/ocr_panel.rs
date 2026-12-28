use gtk4::gdk;
use gtk4::prelude::*;

use crate::ocr::OcrLine;
use crate::ocr::selection::TextSelection;
use crate::ui::chrome;
use crate::ui::controller::{ControllerWeak, EditorController};

fn bar_icon_button(icon_name: &str, label: &str) -> gtk4::Button {
    let button = gtk4::Button::new();
    button.add_css_class("ocr-button");
    let image = gtk4::Image::from_icon_name(icon_name);
    image.set_pixel_size(chrome::TOOLBAR_ICON_PIXEL_SIZE);
    button.set_child(Some(&image));
    button.set_tooltip_text(Some(label));
    button.set_size_request(36, 36);
    button.update_property(&[gtk4::accessible::Property::Label(label)]);
    button
}

#[derive(Clone)]
pub struct OcrPanel {
    pub widget: gtk4::Box,
    status: gtk4::Label,
    copy: gtk4::Button,
    controller: ControllerWeak,
}

impl OcrPanel {
    pub fn new(controller: &EditorController) -> Self {
        let weak = controller.downgrade();
        let widget = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        widget.add_css_class("ocr-bar");
        widget.set_visible(false);

        let status = gtk4::Label::new(Some(""));
        status.set_xalign(0.0);
        status.set_wrap(true);
        status.set_max_width_chars(64);
        status.add_css_class("ocr-status");
        widget.append(&status);

        let select_all = bar_icon_button("snipdraft-select-all-symbolic", "Select All");
        let clear_selection =
            bar_icon_button("snipdraft-clear-selection-symbolic", "Clear Selection");
        let copy = bar_icon_button("snipdraft-copy-selected-symbolic", "Copy Selected");
        copy.set_sensitive(false);
        widget.append(&select_all);
        widget.append(&clear_selection);
        widget.append(&copy);

        {
            let weak = weak.clone();
            let copy = copy.clone();
            select_all.connect_clicked(move |_| {
                let Some(controller) = weak.upgrade() else {
                    return;
                };
                let changed = controller.select_all_text();
                copy.set_sensitive(controller.selected_count() > 0);
                if changed {
                    controller.notify_changed();
                }
            })
        };
        {
            let weak = weak.clone();
            let copy = copy.clone();
            clear_selection.connect_clicked(move |_| {
                let Some(controller) = weak.upgrade() else {
                    return;
                };
                let changed = controller.clear_text_selection();
                copy.set_sensitive(false);
                if changed {
                    controller.notify_changed();
                }
            })
        };
        {
            let weak = weak.clone();
            let status = status.clone();
            copy.connect_clicked(move |_| {
                let Some(controller) = weak.upgrade() else {
                    return;
                };
                let (text, count) = controller.selected_text_and_count();
                if text.is_empty() {
                    return;
                }
                if let Some(display) = gdk::Display::default() {
                    display.clipboard().set_text(&text);
                }
                status.set_text(&format!("Copied {count} line(s)"));
            })
        };

        Self {
            widget,
            status,
            copy,
            controller: weak,
        }
    }

    pub fn hide(&self) {
        self.widget.set_visible(false);
        self.copy.set_sensitive(false);
    }

    fn clear_results(&self) {
        if let Some(controller) = self.controller.upgrade() {
            controller.set_text_selection(None);
        }
        self.copy.set_sensitive(false);
    }

    pub fn show_loading(&self) {
        self.clear_results();
        self.widget.set_visible(true);
        self.status.set_text("Reading text locally");
        if let Some(controller) = self.controller.upgrade() {
            controller.notify_changed();
        }
    }

    pub fn show_empty(&self) {
        self.clear_results();
        self.widget.set_visible(true);
        self.status
            .set_text("No text detected. Try a tighter crop with larger text.");
        if let Some(controller) = self.controller.upgrade() {
            controller.notify_changed();
        }
    }

    pub fn show_error(&self, message: &str) {
        self.clear_results();
        self.widget.set_visible(true);
        self.status.set_text(message);
        if let Some(controller) = self.controller.upgrade() {
            controller.notify_changed();
        }
    }

    pub fn show_lines(&self, lines: Vec<OcrLine>) {
        let count = lines.len();
        if let Some(controller) = self.controller.upgrade() {
            controller.set_text_selection(Some(TextSelection::new(lines)));
        }
        self.copy.set_sensitive(false);
        self.widget.set_visible(true);
        self.status
            .set_text(&format!("Read {count} line(s) · click or drag to select"));
        if let Some(controller) = self.controller.upgrade() {
            controller.notify_changed();
        }
    }

    pub fn sync_from_selection(&self) {
        let selected = self
            .controller
            .upgrade()
            .is_some_and(|controller| controller.selected_count() > 0);
        self.copy.set_sensitive(selected);
    }
}
