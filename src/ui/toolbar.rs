use std::cell::Cell;
use std::rc::Rc;

use gtk4::prelude::*;

use crate::model::annotation::Tool;
use crate::ui::chrome;

#[derive(Clone)]
pub struct ToolbarCallbacks {
    pub on_new: Rc<dyn Fn()>,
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

fn icon_button(icon_name: &str, label: &str) -> gtk4::Button {
    let button = gtk4::Button::from_icon_name(icon_name);
    button.add_css_class("tool-button");
    button.set_valign(gtk4::Align::Center);
    button.set_tooltip_text(Some(label));
    button.set_size_request(44, 44);
    button.update_property(&[gtk4::accessible::Property::Label(label)]);
    button
}

fn icon_toggle(icon_name: &str, label: &str) -> gtk4::ToggleButton {
    let button = gtk4::ToggleButton::new();
    button.add_css_class("tool-button");
    button.set_valign(gtk4::Align::Center);
    let image = gtk4::Image::from_icon_name(icon_name);
    button.set_child(Some(&image));
    button.set_tooltip_text(Some(label));
    button.set_size_request(44, 44);
    button.update_property(&[gtk4::accessible::Property::Label(label)]);
    button
}

pub fn build_toolbar(
    tool: Rc<Cell<Tool>>,
    callbacks: ToolbarCallbacks,
) -> (gtk4::Box, ToolbarHandles) {
    let bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
    bar.add_css_class("snipdraft-toolbar");
    bar.set_hexpand(true);

    let new = chrome::new_button("New");
    let new_callback = callbacks.on_new.clone();
    new.connect_clicked(move |_| new_callback());
    bar.append(&new);

    bar.append(&chrome::separator());

    let pen = icon_toggle("snipdraft-pen-symbolic", "Pen");
    pen.set_active(true);
    let rectangle = icon_toggle("snipdraft-rectangle-symbolic", "Rectangle");
    rectangle.set_group(Some(&pen));
    let arrow = icon_toggle("snipdraft-arrow-symbolic", "Arrow");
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

    bar.append(&chrome::separator());

    let read_text = icon_button("snipdraft-read-text-symbolic", "Read Text");
    let read_callback = callbacks.on_read_text.clone();
    read_text.connect_clicked(move |_| read_callback());
    bar.append(&read_text);

    let undo = icon_button("snipdraft-undo-symbolic", "Undo (Ctrl+Z)");
    let undo_callback = callbacks.on_undo.clone();
    undo.connect_clicked(move |_| undo_callback());
    bar.append(&undo);

    let clear = icon_button("snipdraft-clear-symbolic", "Clear annotations");
    let clear_callback = callbacks.on_clear.clone();
    clear.connect_clicked(move |_| clear_callback());
    bar.append(&clear);

    let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    bar.append(&spacer);

    let copy = icon_button("snipdraft-copy-symbolic", "Copy flattened image");
    let copy_callback = callbacks.on_copy.clone();
    copy.connect_clicked(move |_| copy_callback());
    bar.append(&copy);

    let save = icon_button("snipdraft-save-symbolic", "Save annotated image (Ctrl+S)");
    let save_callback = callbacks.on_save.clone();
    save.connect_clicked(move |_| save_callback());
    bar.append(&save);

    let close = icon_button("snipdraft-close-symbolic", "Close");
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
