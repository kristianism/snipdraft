use std::cell::RefCell;
use std::rc::Rc;

use gtk4::gdk;
use gtk4::prelude::*;

use crate::model::geometry::IntRect;
use crate::ocr::OcrLine;

struct OcrRow {
    check: gtk4::CheckButton,
    line: OcrLine,
}

fn panel_icon_button(icon_name: &str, label: &str) -> gtk4::Button {
    let button = gtk4::Button::from_icon_name(icon_name);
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
    on_highlight: Rc<dyn Fn(Option<IntRect>)>,
}

impl OcrPanel {
    pub fn new(on_highlight: Rc<dyn Fn(Option<IntRect>)>) -> Self {
        let widget = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        widget.set_width_request(320);
        widget.set_margin_top(12);
        widget.set_margin_bottom(12);
        widget.set_margin_start(12);
        widget.set_margin_end(12);
        widget.set_visible(false);

        let title = gtk4::Label::new(Some("Read Text"));
        title.set_xalign(0.0);
        title.add_css_class("title-4");
        widget.append(&title);

        let status = gtk4::Label::new(Some(""));
        status.set_xalign(0.0);
        status.set_wrap(true);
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

        {
            let rows = rows.clone();
            let copy = copy.clone();
            select_all.connect_clicked(move |_| {
                for row in rows.borrow().iter() {
                    row.check.set_active(true);
                }
                copy.set_sensitive(!rows.borrow().is_empty());
            });
        }
        {
            let rows = rows.clone();
            let copy = copy.clone();
            clear_selection.connect_clicked(move |_| {
                for row in rows.borrow().iter() {
                    row.check.set_active(false);
                }
                copy.set_sensitive(false);
            });
        }
        {
            let rows = rows.clone();
            let status = status.clone();
            copy.connect_clicked(move |_| {
                let selected: Vec<String> = rows
                    .borrow()
                    .iter()
                    .filter(|row| row.check.is_active())
                    .map(|row| row.line.text.clone())
                    .collect();
                if selected.is_empty() {
                    return;
                }
                let text = selected.join("\n");
                if let Some(display) = gdk::Display::default() {
                    display.clipboard().set_text(&text);
                }
                status.set_text(&format!("Copied {} line(s)", selected.len()));
            });
        }

        Self {
            widget,
            status,
            results,
            copy,
            rows,
            on_highlight,
        }
    }

    fn clear_results(&self) {
        while let Some(child) = self.results.first_child() {
            self.results.remove(&child);
        }
        self.rows.borrow_mut().clear();
        self.copy.set_sensitive(false);
        (self.on_highlight)(None);
    }

    pub fn show_loading(&self) {
        self.clear_results();
        self.widget.set_visible(true);
        self.status.set_text("Reading text locally");
        let spinner = gtk4::Spinner::new();
        spinner.start();
        spinner.set_halign(gtk4::Align::Start);
        self.results.append(&spinner);
    }

    pub fn show_empty(&self) {
        self.clear_results();
        self.widget.set_visible(true);
        self.status
            .set_text("No text detected. Try a tighter crop with larger text.");
    }

    pub fn show_error(&self, message: &str) {
        self.clear_results();
        self.widget.set_visible(true);
        self.status.set_text(message);
    }

    pub fn show_lines(&self, lines: Vec<OcrLine>) {
        self.clear_results();
        self.widget.set_visible(true);
        self.status.set_text("");
        for line in lines {
            let check = gtk4::CheckButton::with_label(&line.text);
            check.set_tooltip_text(Some(&line.text));
            check.set_margin_top(4);
            check.set_margin_bottom(4);

            let bounds = line.bounds;
            let on_highlight = self.on_highlight.clone();
            let motion = gtk4::EventControllerMotion::new();
            {
                let on_highlight = on_highlight.clone();
                motion.connect_enter(move |_, _, _| on_highlight(Some(bounds)));
            }
            {
                let on_highlight = on_highlight.clone();
                motion.connect_leave(move |_| on_highlight(None));
            }
            check.add_controller(motion);

            let focus = gtk4::EventControllerFocus::new();
            {
                let on_highlight = on_highlight.clone();
                focus.connect_enter(move |_| on_highlight(Some(bounds)));
            }
            {
                let on_highlight = on_highlight.clone();
                focus.connect_leave(move |_| on_highlight(None));
            }
            check.add_controller(focus);

            let rows = self.rows.clone();
            let copy = self.copy.clone();
            check.connect_toggled(move |_| {
                let any = rows.borrow().iter().any(|row| row.check.is_active());
                copy.set_sensitive(any);
            });

            self.results.append(&check);
            self.rows.borrow_mut().push(OcrRow { check, line });
        }
    }

    pub fn selected_text(&self) -> String {
        self.rows
            .borrow()
            .iter()
            .filter(|row| row.check.is_active())
            .map(|row| row.line.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }
}
