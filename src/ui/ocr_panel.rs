use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk4::gdk;
use gtk4::prelude::*;

use crate::ocr::OcrLine;
use crate::ocr::selection::TextSelection;

struct OcrRow {
    check: gtk4::CheckButton,
    index: usize,
}

fn panel_icon_button(icon_name: &str, label: &str) -> gtk4::Button {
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
    results: gtk4::Box,
    copy: gtk4::Button,
    rows: Rc<RefCell<Vec<OcrRow>>>,
    selection: Rc<RefCell<Option<TextSelection>>>,
    syncing: Rc<Cell<bool>>,
    on_change: Rc<dyn Fn()>,
}

impl OcrPanel {
    pub fn new(selection: Rc<RefCell<Option<TextSelection>>>, on_change: Rc<dyn Fn()>) -> Self {
        let widget = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        widget.set_width_request(320);
        widget.add_css_class("ocr-panel");
        widget.set_visible(false);

        let title = gtk4::Label::new(Some("Read Text"));
        title.set_xalign(0.0);
        title.add_css_class("ocr-title");
        widget.append(&title);

        let status = gtk4::Label::new(Some(""));
        status.set_xalign(0.0);
        status.set_wrap(true);
        status.add_css_class("ocr-status");
        widget.append(&status);

        let results = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
        let scroller = gtk4::ScrolledWindow::new();
        scroller.set_hexpand(true);
        scroller.set_vexpand(true);
        scroller.set_min_content_height(180);
        scroller.set_child(Some(&results));
        widget.append(&scroller);

        let buttons = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        let select_all = panel_icon_button("snipdraft-select-all-symbolic", "Select All");
        let clear_selection =
            panel_icon_button("snipdraft-clear-selection-symbolic", "Clear Selection");
        let copy = panel_icon_button("snipdraft-copy-selected-symbolic", "Copy Selected");
        copy.set_sensitive(false);
        buttons.append(&select_all);
        buttons.append(&clear_selection);
        buttons.append(&copy);
        widget.append(&buttons);

        let rows: Rc<RefCell<Vec<OcrRow>>> = Rc::new(RefCell::new(Vec::new()));
        let syncing = Rc::new(Cell::new(false));

        {
            let selection = selection.clone();
            let rows = rows.clone();
            let copy = copy.clone();
            let syncing = syncing.clone();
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
                sync_rows(&rows, &selection, &syncing);
                copy.set_sensitive(has_selection(&selection));
                if changed {
                    on_change();
                }
            });
        }
        {
            let selection = selection.clone();
            let rows = rows.clone();
            let copy = copy.clone();
            let syncing = syncing.clone();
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
                sync_rows(&rows, &selection, &syncing);
                copy.set_sensitive(has_selection(&selection));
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
            results,
            copy,
            rows,
            selection,
            syncing,
            on_change,
        }
    }

    fn clear_results(&self) {
        while let Some(child) = self.results.first_child() {
            self.results.remove(&child);
        }
        self.rows.borrow_mut().clear();
        self.copy.set_sensitive(false);
    }

    pub fn show_loading(&self) {
        self.clear_results();
        *self.selection.borrow_mut() = None;
        (self.on_change)();
        self.widget.set_visible(true);
        self.status.set_text("Reading text locally");
        let spinner = gtk4::Spinner::new();
        spinner.start();
        spinner.set_halign(gtk4::Align::Start);
        self.results.append(&spinner);
    }

    pub fn show_empty(&self) {
        self.clear_results();
        *self.selection.borrow_mut() = None;
        (self.on_change)();
        self.widget.set_visible(true);
        self.status
            .set_text("No text detected. Try a tighter crop with larger text.");
    }

    pub fn show_error(&self, message: &str) {
        self.clear_results();
        *self.selection.borrow_mut() = None;
        (self.on_change)();
        self.widget.set_visible(true);
        self.status.set_text(message);
    }

    pub fn show_lines(&self, lines: Vec<OcrLine>) {
        self.clear_results();
        self.widget.set_visible(true);
        self.status.set_text("");
        *self.selection.borrow_mut() = Some(TextSelection::new(lines));
        let lines = self
            .selection
            .borrow()
            .as_ref()
            .map(|selection| selection.lines().to_vec())
            .unwrap_or_default();
        for (index, line) in lines.into_iter().enumerate() {
            let check = gtk4::CheckButton::with_label(&line.text);
            check.add_css_class("ocr-row");
            check.set_tooltip_text(Some(&line.text));
            check.set_margin_top(4);
            check.set_margin_bottom(4);

            let selection = self.selection.clone();
            let copy = self.copy.clone();
            let syncing = self.syncing.clone();
            let on_change = self.on_change.clone();
            check.connect_toggled(move |check| {
                if syncing.get() {
                    return;
                }
                let changed = {
                    let mut state = selection.borrow_mut();
                    if let Some(selection) = state.as_mut() {
                        selection.set_selected(index, check.is_active())
                    } else {
                        false
                    }
                };
                copy.set_sensitive(has_selection(&selection));
                if changed {
                    on_change();
                }
            });

            self.results.append(&check);
            self.rows.borrow_mut().push(OcrRow { check, index });
        }
        (self.on_change)();
    }

    pub fn sync_from_selection(&self) {
        let active: Vec<bool> = {
            let state = self.selection.borrow();
            state
                .as_ref()
                .map(|selection| {
                    (0..selection.lines().len())
                        .map(|index| selection.is_selected(index))
                        .collect()
                })
                .unwrap_or_default()
        };
        self.syncing.set(true);
        for row in self.rows.borrow().iter() {
            let selected = active.get(row.index).copied().unwrap_or(false);
            row.check.set_active(selected);
        }
        self.syncing.set(false);
        self.copy
            .set_sensitive(active.iter().any(|selected| *selected));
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

fn sync_rows(
    rows: &Rc<RefCell<Vec<OcrRow>>>,
    selection: &Rc<RefCell<Option<TextSelection>>>,
    syncing: &Rc<Cell<bool>>,
) {
    let active: Vec<bool> = {
        let state = selection.borrow();
        state
            .as_ref()
            .map(|selection| {
                (0..selection.lines().len())
                    .map(|index| selection.is_selected(index))
                    .collect()
            })
            .unwrap_or_default()
    };
    syncing.set(true);
    for row in rows.borrow().iter() {
        let selected = active.get(row.index).copied().unwrap_or(false);
        row.check.set_active(selected);
    }
    syncing.set(false);
}
