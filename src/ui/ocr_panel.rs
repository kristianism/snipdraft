use std::cell::RefCell;
use std::rc::Rc;

use gtk4::gdk;
use gtk4::prelude::*;

use crate::ocr::OcrLine;
use crate::ocr::selection::TextSelection;

fn bar_icon_button(icon_name: &str, label: &str) -> gtk4::Button {
    let button = gtk4::Button::from_icon_name(icon_name);
    button.add_css_class("ocr-button");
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
    selection: Rc<RefCell<Option<TextSelection>>>,
    on_change: Rc<dyn Fn()>,
}

impl OcrPanel {
    pub fn new(selection: Rc<RefCell<Option<TextSelection>>>, on_change: Rc<dyn Fn()>) -> Self {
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
            let selection = selection.clone();
            let copy = copy.clone();
            let on_change = on_change.clone();
            select_all.connect_clicked(move |_| {
                let changed = {
                    let mut state = selection.borrow_mut();
                    if let Some(selection) = state.as_mut() {
                        let before = selection.selected_text();
                        selection.select_all();
                        selection.selected_text() != before
                    } else {
                        false
                    }
                };
                copy.set_sensitive(has_selection(&selection));
                if changed {
                    on_change();
                }
            });
        }
        {
            let selection = selection.clone();
            let copy = copy.clone();
            let on_change = on_change.clone();
            clear_selection.connect_clicked(move |_| {
                let changed = {
                    let mut state = selection.borrow_mut();
                    if let Some(selection) = state.as_mut() {
                        let before = selection.selected_text();
                        selection.clear();
                        selection.selected_text() != before
                    } else {
                        false
                    }
                };
                copy.set_sensitive(false);
                if changed {
                    on_change();
                }
            });
        }
        {
            let selection = selection.clone();
            let status = status.clone();
            copy.connect_clicked(move |_| {
                let (text, count) = {
                    let state = selection.borrow();
                    let Some(selection) = state.as_ref() else {
                        return;
                    };
                    (selection.selected_text(), selection.selected_count())
                };
                if text.is_empty() {
                    return;
                }
                if let Some(display) = gdk::Display::default() {
                    display.clipboard().set_text(&text);
                }
                status.set_text(&format!("Copied {count} line(s)"));
            });
        }

        Self {
            widget,
            status,
            copy,
            selection,
            on_change,
        }
    }

    fn clear_results(&self) {
        *self.selection.borrow_mut() = None;
        self.copy.set_sensitive(false);
    }

    pub fn show_loading(&self) {
        self.clear_results();
        self.widget.set_visible(true);
        self.status.set_text("Reading text locally");
        (self.on_change)();
    }

    pub fn show_empty(&self) {
        self.clear_results();
        self.widget.set_visible(true);
        self.status
            .set_text("No text detected. Try a tighter crop with larger text.");
        (self.on_change)();
    }

    pub fn show_error(&self, message: &str) {
        self.clear_results();
        self.widget.set_visible(true);
        self.status.set_text(message);
        (self.on_change)();
    }

    pub fn show_lines(&self, lines: Vec<OcrLine>) {
        let count = lines.len();
        *self.selection.borrow_mut() = Some(TextSelection::new(lines));
        self.copy.set_sensitive(false);
        self.widget.set_visible(true);
        self.status
            .set_text(&format!("Read {count} line(s) · click or drag to select"));
        (self.on_change)();
    }

    pub fn sync_from_selection(&self) {
        self.copy.set_sensitive(has_selection(&self.selection));
    }

    pub fn selected_text(&self) -> String {
        self.selection
            .borrow()
            .as_ref()
            .map(|selection| selection.selected_text())
            .unwrap_or_default()
    }
}

fn has_selection(selection: &Rc<RefCell<Option<TextSelection>>>) -> bool {
    selection
        .borrow()
        .as_ref()
        .map(|selection| selection.selected_count() > 0)
        .unwrap_or(false)
}
