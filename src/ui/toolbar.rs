use gtk4::prelude::*;

use crate::model::annotation::{Color, Tool};
use crate::ui::chrome;
use crate::ui::controller::EditorController;

const COLOR_OPTIONS: [(&str, &str, Color); 5] = [
    ("annotation-color-red", "Red", Color::RED),
    ("annotation-color-amber", "Amber", Color::AMBER),
    ("annotation-color-green", "Green", Color::GREEN),
    ("annotation-color-blue", "Blue", Color::BLUE),
    ("annotation-color-purple", "Purple", Color::PURPLE),
];

pub struct ToolbarCallbacks {
    pub on_new: Box<dyn Fn()>,
    pub on_undo: Box<dyn Fn()>,
    pub on_clear: Box<dyn Fn()>,
    pub on_read_text: Box<dyn Fn()>,
    pub on_copy: Box<dyn Fn()>,
    pub on_save: Box<dyn Fn()>,
    pub on_close: Box<dyn Fn()>,
}

pub struct ToolbarHandles {
    pub save: gtk4::Button,
    pub undo: gtk4::Button,
    pub clear: gtk4::Button,
}

fn icon_button(icon_name: &str, label: &str) -> gtk4::Button {
    let button = gtk4::Button::new();
    button.add_css_class("tool-button");
    button.set_valign(gtk4::Align::Center);
    let image = gtk4::Image::from_icon_name(icon_name);
    image.set_pixel_size(chrome::TOOLBAR_ICON_PIXEL_SIZE);
    button.set_child(Some(&image));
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
    image.set_pixel_size(chrome::TOOLBAR_ICON_PIXEL_SIZE);
    button.set_child(Some(&image));
    button.set_tooltip_text(Some(label));
    button.set_size_request(44, 44);
    button.update_property(&[gtk4::accessible::Property::Label(label)]);
    button
}

fn color_menu(controller: &EditorController) -> gtk4::MenuButton {
    let button = gtk4::MenuButton::new();
    button.add_css_class("tool-button");
    button.set_has_frame(false);
    button.set_valign(gtk4::Align::Center);
    button.set_size_request(44, 44);

    let icon = gtk4::Image::from_icon_name("snipdraft-color-symbolic");
    icon.add_css_class(COLOR_OPTIONS[0].0);
    icon.set_pixel_size(chrome::TOOLBAR_ICON_PIXEL_SIZE);
    button.set_child(Some(&icon));

    let popover = gtk4::Popover::new();
    popover.add_css_class("snipdraft-popover");
    let content = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    let heading = gtk4::Label::new(Some("Annotation color"));
    heading.set_xalign(0.0);
    heading.add_css_class("menu-caption");
    content.append(&heading);

    let swatches = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
    swatches.add_css_class("color-palette");

    let mut first_toggle: Option<gtk4::ToggleButton> = None;
    for (index, (css_class, name, color)) in COLOR_OPTIONS.into_iter().enumerate() {
        let toggle = gtk4::ToggleButton::new();
        toggle.add_css_class("tool-button");
        toggle.add_css_class("color-swatch");
        toggle.set_valign(gtk4::Align::Center);
        toggle.set_size_request(44, 44);

        let swatch = gtk4::Image::from_icon_name("snipdraft-color-symbolic");
        swatch.add_css_class(css_class);
        swatch.set_pixel_size(chrome::TOOLBAR_ICON_PIXEL_SIZE);
        toggle.set_child(Some(&swatch));
        toggle.set_tooltip_text(Some(name));
        toggle.update_property(&[gtk4::accessible::Property::Label(name)]);

        if index == 0 {
            toggle.set_active(true);
        }
        if let Some(first) = &first_toggle {
            toggle.set_group(Some(first));
        } else {
            first_toggle = Some(toggle.clone());
        }

        let controller = EditorController::clone(controller);
        let icon = icon.clone();
        let button_for_toggle = button.clone();
        let popover_for_toggle = popover.clone();
        toggle.connect_toggled(move |toggle| {
            if !toggle.is_active() {
                return;
            }
            controller.set_annotation_color(color);
            for (old_class, _, _) in COLOR_OPTIONS {
                icon.remove_css_class(old_class);
            }
            icon.add_css_class(css_class);
            let label = format!("Annotation color: {name}");
            button_for_toggle.set_tooltip_text(Some(&label));
            button_for_toggle.update_property(&[gtk4::accessible::Property::Label(&label)]);
            popover_for_toggle.popdown();
        });

        swatches.append(&toggle);
    }

    content.append(&swatches);
    popover.set_child(Some(&content));
    button.set_popover(Some(&popover));
    let initial_label = format!("Annotation color: {}", COLOR_OPTIONS[0].1);
    button.set_tooltip_text(Some(&initial_label));
    button.update_property(&[gtk4::accessible::Property::Label(&initial_label)]);
    button
}

pub fn build_toolbar(
    controller: &EditorController,
    callbacks: ToolbarCallbacks,
) -> (gtk4::Box, ToolbarHandles) {
    let bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 1);
    bar.add_css_class("snipdraft-toolbar");
    bar.set_hexpand(true);

    let new = chrome::new_button("New");
    let new_callback = callbacks.on_new;
    new.connect_clicked(move |_| new_callback());
    bar.append(&new);

    bar.append(&chrome::separator());

    let pen = icon_toggle("snipdraft-pen-symbolic", "Pen");
    pen.set_active(true);
    let rectangle = icon_toggle("snipdraft-rectangle-symbolic", "Rectangle");
    rectangle.set_group(Some(&pen));
    let ellipse = icon_toggle("snipdraft-ellipse-symbolic", "Ellipse");
    ellipse.set_group(Some(&pen));
    let arrow = icon_toggle("snipdraft-arrow-symbolic", "Arrow");
    arrow.set_group(Some(&pen));
    let line = icon_toggle("snipdraft-line-symbolic", "Line");
    line.set_group(Some(&pen));

    for (button, selected_tool) in [
        (&pen, Tool::Pen),
        (&rectangle, Tool::Rectangle),
        (&ellipse, Tool::Ellipse),
        (&arrow, Tool::Arrow),
        (&line, Tool::Line),
    ] {
        let controller = EditorController::clone(controller);
        button.connect_clicked(move |_| {
            controller.set_tool(selected_tool);
        });
        bar.append(button);
    }

    bar.append(&color_menu(controller));

    bar.append(&chrome::separator());

    let read_text = icon_button("snipdraft-read-text-symbolic", "Read Text");
    let read_callback = callbacks.on_read_text;
    read_text.connect_clicked(move |_| read_callback());
    bar.append(&read_text);

    let undo = icon_button("snipdraft-undo-symbolic", "Undo (Ctrl+Z)");
    let undo_callback = callbacks.on_undo;
    undo.connect_clicked(move |_| undo_callback());
    bar.append(&undo);

    let clear = icon_button("snipdraft-clear-symbolic", "Clear annotations");
    let clear_callback = callbacks.on_clear;
    clear.connect_clicked(move |_| clear_callback());
    bar.append(&clear);

    let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    bar.append(&spacer);

    let copy = icon_button("snipdraft-copy-symbolic", "Copy flattened image");
    let copy_callback = callbacks.on_copy;
    copy.connect_clicked(move |_| copy_callback());
    bar.append(&copy);

    let save = icon_button("snipdraft-save-symbolic", "Save annotated image (Ctrl+S)");
    let save_callback = callbacks.on_save;
    save.connect_clicked(move |_| save_callback());
    bar.append(&save);

    let close = icon_button("snipdraft-close-symbolic", "Close");
    let close_callback = callbacks.on_close;
    close.connect_clicked(move |_| close_callback());
    bar.append(&close);

    (bar, ToolbarHandles { save, undo, clear })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::document::Document;
    use std::path::PathBuf;

    #[test]
    #[ignore = "requires an X display"]
    fn toolbar_fits_640_editor_width() {
        gtk4::init().expect("GTK init");
        let display = gtk4::gdk::Display::default().expect("default display");
        crate::ui::theme::install(&display);
        let controller = EditorController::new(Document::new(
            cairo::ImageSurface::create(cairo::Format::ARgb32, 8, 8).unwrap(),
            PathBuf::from("/tmp/snipdraft-toolbar-test.png"),
        ));
        let (bar, _handles) = build_toolbar(
            &controller,
            ToolbarCallbacks {
                on_new: Box::new(|| {}),
                on_undo: Box::new(|| {}),
                on_clear: Box::new(|| {}),
                on_read_text: Box::new(|| {}),
                on_copy: Box::new(|| {}),
                on_save: Box::new(|| {}),
                on_close: Box::new(|| {}),
            },
        );
        let (min, _, _, _) = bar.measure(gtk4::Orientation::Horizontal, -1);
        assert!(
            min <= 640,
            "toolbar minimum width {min} must fit the 640 px editor minimum"
        );
    }
}
