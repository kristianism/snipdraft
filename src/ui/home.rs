use std::rc::Rc;

use gtk4::prelude::*;

use crate::ui::chrome;

pub fn hide_home_windows(app: &gtk4::Application) -> Vec<gtk4::Window> {
    let mut hidden = Vec::new();
    for window in app.windows() {
        if window.has_css_class("snipdraft-home") {
            window.set_visible(false);
            hidden.push(window);
        }
    }
    hidden
}

pub fn open_home(app: &gtk4::Application) {
    let window = gtk4::ApplicationWindow::new(app);
    window.add_css_class("snipdraft-window");
    window.add_css_class("snipdraft-home");
    window.set_title(Some("Snipdraft"));
    window.set_default_size(600, 330);
    window.set_size_request(420, 280);
    window.set_titlebar(Some(&chrome::title_bar("Snipdraft")));

    let new_callback: Rc<dyn Fn()> = Rc::new({
        let app = app.clone();
        let window = window.clone();
        move || {
            window.set_visible(false);
            let app_capture = app.clone();
            let window_done = window.clone();
            crate::app::schedule_capture_for_ui(
                &app_capture,
                Rc::new(move |success| {
                    if success {
                        window_done.close();
                    } else {
                        window_done.set_visible(true);
                        window_done.present();
                    }
                }),
            );
        }
    });

    let toolbar = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    toolbar.add_css_class("snipdraft-toolbar");

    let new = chrome::new_button("New");
    {
        let new_callback = new_callback.clone();
        new.connect_clicked(move |_| new_callback());
    }
    toolbar.append(&new);

    let snip = gtk4::Button::new();
    snip.add_css_class("tool-button");
    snip.add_css_class("mode-button");
    snip.add_css_class("mode-selected");
    snip.set_child(Some(&gtk4::Image::from_icon_name(
        "snipdraft-snip-symbolic",
    )));
    snip.set_tooltip_text(Some("Snip region (selected)"));
    snip.update_property(&[gtk4::accessible::Property::Label("Snip region, selected")]);
    {
        let new_callback = new_callback.clone();
        snip.connect_clicked(move |_| new_callback());
    }
    toolbar.append(&snip);

    let rectangle = gtk4::Button::new();
    rectangle.add_css_class("tool-button");
    rectangle.set_child(Some(&gtk4::Image::from_icon_name(
        "snipdraft-rectangle-symbolic",
    )));
    rectangle.set_tooltip_text(Some("Rectangular snip"));
    rectangle.update_property(&[gtk4::accessible::Property::Label("Rectangular snip")]);
    {
        let new_callback = new_callback.clone();
        rectangle.connect_clicked(move |_| new_callback());
    }
    toolbar.append(&rectangle);

    let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    toolbar.append(&spacer);
    toolbar.append(&chrome::more_button());

    let body = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    body.add_css_class("home-body");
    body.set_hexpand(true);
    body.set_vexpand(true);

    let hint = gtk4::Label::new(Some(
        "Press <b>Ctrl</b> + <b>Alt</b> + <b>S</b> to start a snip",
    ));
    hint.set_use_markup(true);
    hint.add_css_class("home-hint");
    hint.set_halign(gtk4::Align::Center);
    hint.set_valign(gtk4::Align::Center);
    hint.set_hexpand(true);
    hint.set_vexpand(true);
    hint.update_property(&[gtk4::accessible::Property::Label(
        "Press Ctrl + Alt + S to start a snip",
    )]);
    body.append(&hint);

    let root = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    root.append(&toolbar);
    root.append(&body);
    window.set_child(Some(&root));
    window.present();
}
