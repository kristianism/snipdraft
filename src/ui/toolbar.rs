use std::cell::Cell;
use std::rc::Rc;

use gtk4::prelude::*;

use crate::model::annotation::Tool;

#[derive(Clone)]
pub struct ToolbarCallbacks {
    pub on_undo: Rc<dyn Fn()>,
    pub on_clear: Rc<dyn Fn()>,
    pub on_read_text: Rc<dyn Fn()>,
    pub on_copy: Rc<dyn Fn()>,
    pub on_save: Rc<dyn Fn()>,
    pub on_close: Rc<dyn Fn()>,
}

pub struct ToolbarHandles {
    pub save: gtk4::Button,
    pub undo: gtk4::Button,
    pub clear: gtk4::Button,
    pub read_text: gtk4::Button,
}

pub fn build_toolbar(
    tool: Rc<Cell<Tool>>,
    callbacks: ToolbarCallbacks,
) -> (gtk4::Box, ToolbarHandles) {
    let bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    bar.set_margin_top(12);
    bar.set_margin_bottom(12);
    bar.set_margin_start(18);
    bar.set_margin_end(18);

    let pen = gtk4::ToggleButton::with_label("Pen");
    pen.set_active(true);
    let rectangle = gtk4::ToggleButton::with_label("Rectangle");
    rectangle.set_group(Some(&pen));
    let arrow = gtk4::ToggleButton::with_label("Arrow");
    arrow.set_group(Some(&pen));

    for (button, selected_tool) in [
        (&pen, Tool::Pen),
        (&rectangle, Tool::Rectangle),
        (&arrow, Tool::Arrow),
    ] {
        let tool_state = tool.clone();
        button.connect_toggled(move |toggle| {
            if toggle.is_active() {
                tool_state.set(selected_tool);
            }
        });
        bar.append(button);
    }

    let undo = gtk4::Button::with_label("Undo");
    let undo_callback = callbacks.on_undo.clone();
    undo.connect_clicked(move |_| undo_callback());
    bar.append(&undo);

    let clear = gtk4::Button::with_label("Clear");
    let clear_callback = callbacks.on_clear.clone();
    clear.connect_clicked(move |_| clear_callback());
    bar.append(&clear);

    let read_text = gtk4::Button::with_label("Read Text");
    read_text.set_tooltip_text(Some("Read text locally"));
    let read_callback = callbacks.on_read_text.clone();
    read_text.connect_clicked(move |_| read_callback());
    bar.append(&read_text);

    let copy = gtk4::Button::with_label("Copy");
    let copy_callback = callbacks.on_copy.clone();
    copy.connect_clicked(move |_| copy_callback());
    bar.append(&copy);

    let save = gtk4::Button::with_label("Save");
    save.add_css_class("suggested-action");
    let save_callback = callbacks.on_save.clone();
    save.connect_clicked(move |_| save_callback());
    bar.append(&save);

    let close = gtk4::Button::with_label("Close");
    let close_callback = callbacks.on_close.clone();
    close.connect_clicked(move |_| close_callback());
    bar.append(&close);

    (
        bar,
        ToolbarHandles {
            save,
            undo,
            clear,
            read_text,
        },
    )
}
