use gtk4::gdk;
use gtk4::gdk::prelude::ToplevelExt as _;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

/// Toolbar, selection-overlay, and OCR action-bar glyph size in logical pixels.
pub(crate) const TOOLBAR_ICON_PIXEL_SIZE: i32 = 20;
/// Title-bar application icon size in logical pixels.
pub(crate) const TITLEBAR_ICON_PIXEL_SIZE: i32 = 22;

const _: () = assert!(TOOLBAR_ICON_PIXEL_SIZE >= 20);
const _: () = assert!(TITLEBAR_ICON_PIXEL_SIZE >= 22);

/// Pointer travel in logical pixels before a title-bar press starts a window move.
pub(crate) const TITLEBAR_DRAG_THRESHOLD: f64 = 8.0;

/// Whether a title-bar press at the pointer offset should begin a window move.
pub(crate) fn titlebar_drag_reached(offset_x: f64, offset_y: f64) -> bool {
    offset_x * offset_x + offset_y * offset_y >= TITLEBAR_DRAG_THRESHOLD * TITLEBAR_DRAG_THRESHOLD
}

#[derive(Default)]
struct TitlePress {
    x: f64,
    y: f64,
    device: Option<gdk::Device>,
    button: u32,
    active: bool,
}

fn attach_window_drag(widget: &impl IsA<gtk4::Widget>, window: &gtk4::Window) {
    let source = widget.clone().upcast::<gtk4::Widget>();
    let press = Rc::new(RefCell::new(TitlePress::default()));

    // The click gesture records the press and claims it so GtkWindowHandle
    // does not start a move on its own, and toggles maximize on double-click.
    let click = gtk4::GestureClick::new();
    click.set_button(gdk::BUTTON_PRIMARY);
    {
        let press = Rc::clone(&press);
        let window = window.clone();
        click.connect_pressed(move |gesture, n_press, x, y| {
            if n_press > 1 {
                if n_press == 2 {
                    if window.is_maximized() {
                        window.unmaximize();
                    } else {
                        window.maximize();
                    }
                }
                *press.borrow_mut() = TitlePress::default();
                let _ = gesture.set_state(gtk4::EventSequenceState::Claimed);
                return;
            }
            *press.borrow_mut() = TitlePress {
                x,
                y,
                device: gesture.device(),
                button: gesture.current_button(),
                active: true,
            };
            let _ = gesture.set_state(gtk4::EventSequenceState::Claimed);
        });
    };
    {
        let press = Rc::clone(&press);
        click.connect_released(move |_, _, _, _| {
            press.borrow_mut().active = false;
        });
    };
    widget.add_controller(click.clone());

    // Motion is tracked with a plain controller because the claimed click
    // gesture does not forward drag updates. The window move starts only once
    // the pointer travels past the threshold, so a click with a little hand
    // jitter does not enter a window-manager move grab.
    let motion = gtk4::EventControllerMotion::new();
    {
        let press = Rc::clone(&press);
        let source = source.clone();
        let window = window.clone();
        let click = click.clone();
        motion.connect_motion(move |controller, x, y| {
            let (device, button, press_x, press_y) = {
                let mut press = press.borrow_mut();
                if !press.active || !titlebar_drag_reached(x - press.x, y - press.y) {
                    return;
                }
                press.active = false;
                let Some(device) = press.device.clone() else {
                    return;
                };
                let Ok(button) = i32::try_from(press.button) else {
                    return;
                };
                (device, button, press.x, press.y)
            };
            let Some((root_x, root_y)) = source.translate_coordinates(&window, press_x, press_y)
            else {
                return;
            };
            let Some(surface) = source.native().and_then(|native| native.surface()) else {
                return;
            };
            let Some(toplevel) = surface.downcast_ref::<gdk::Toplevel>() else {
                return;
            };
            toplevel.begin_move(
                &device,
                button,
                root_x,
                root_y,
                controller.current_event_time(),
            );
            click.reset();
        });
    };
    widget.add_controller(motion);
}

pub fn title_bar(window: &impl IsA<gtk4::Window>, title: &str) -> gtk4::WindowHandle {
    let handle = gtk4::WindowHandle::new();
    handle.add_css_class("snipdraft-titlebar");
    let bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    bar.add_css_class("snipdraft-header");
    bar.set_hexpand(true);

    let left = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    left.set_hexpand(true);
    left.set_margin_start(8);

    let icon = gtk4::Image::from_icon_name(crate::app::APPLICATION_ID);
    icon.set_pixel_size(TITLEBAR_ICON_PIXEL_SIZE);
    icon.add_css_class("app-icon");
    let label = gtk4::Label::new(Some(title));
    label.add_css_class("snipdraft-title");
    left.append(&icon);
    left.append(&label);

    let window = window.clone().upcast::<gtk4::Window>();
    attach_window_drag(&left, &window);

    let controls = gtk4::WindowControls::new(gtk4::PackType::End);
    bar.append(&left);
    bar.append(&controls);
    handle.set_child(Some(&bar));
    handle
}

pub fn new_button(label: &str) -> gtk4::Button {
    let button = gtk4::Button::new();
    button.add_css_class("new-button");
    button.set_valign(gtk4::Align::Center);
    button.update_property(&[gtk4::accessible::Property::Label(label)]);

    let content = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    content.set_halign(gtk4::Align::Center);
    content.set_valign(gtk4::Align::Center);
    let icon = gtk4::Image::from_icon_name("snipdraft-new-symbolic");
    icon.add_css_class("accent-icon");
    icon.set_pixel_size(TOOLBAR_ICON_PIXEL_SIZE);
    icon.set_valign(gtk4::Align::Center);
    let text = gtk4::Label::new(Some(label));
    text.set_valign(gtk4::Align::Center);
    content.append(&icon);
    content.append(&text);
    button.set_child(Some(&content));
    button
}

pub fn separator() -> gtk4::Separator {
    let separator = gtk4::Separator::new(gtk4::Orientation::Vertical);
    separator.add_css_class("toolbar-separator");
    separator
}

pub fn more_button() -> gtk4::MenuButton {
    let button = gtk4::MenuButton::new();
    let icon = gtk4::Image::from_icon_name("snipdraft-more-symbolic");
    icon.set_pixel_size(TOOLBAR_ICON_PIXEL_SIZE);
    button.set_child(Some(&icon));
    button.add_css_class("tool-button");
    button.set_valign(gtk4::Align::Center);
    button.set_size_request(44, 44);
    button.set_tooltip_text(Some("More options"));
    button.update_property(&[gtk4::accessible::Property::Label("More options")]);

    let popover = gtk4::Popover::new();
    popover.add_css_class("snipdraft-popover");
    let content = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    content.set_margin_top(10);
    content.set_margin_bottom(10);
    content.set_margin_start(12);
    content.set_margin_end(12);
    let heading = gtk4::Label::new(Some(&format!("Snipdraft {}", env!("CARGO_PKG_VERSION"))));
    heading.set_xalign(0.0);
    let caption = gtk4::Label::new(Some(
        "Local screenshots, annotation, and Read Text.\nNo account, upload, or telemetry.",
    ));
    caption.set_xalign(0.0);
    caption.add_css_class("menu-caption");
    content.append(&heading);
    content.append(&caption);
    popover.set_child(Some(&content));
    button.set_popover(Some(&popover));
    button
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titlebar_click_without_movement_does_not_start_a_move() {
        assert!(!titlebar_drag_reached(0.0, 0.0));
        assert!(!titlebar_drag_reached(1.0, 1.0));
        assert!(!titlebar_drag_reached(2.0, 2.0));
        assert!(!titlebar_drag_reached(-5.0, 5.0));
        assert!(!titlebar_drag_reached(7.9, 0.0));
    }

    #[test]
    fn titlebar_drag_past_threshold_starts_a_move() {
        assert!(titlebar_drag_reached(8.0, 0.0));
        assert!(titlebar_drag_reached(0.0, -8.0));
        assert!(titlebar_drag_reached(6.0, 6.0));
        assert!(titlebar_drag_reached(80.0, 64.0));
    }
}
