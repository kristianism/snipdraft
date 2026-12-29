use std::cell::{Cell, RefCell};
use std::rc::Rc;

use cairo::ImageSurface;
use gtk4::gdk;
use gtk4::prelude::*;

use crate::model::geometry::{CanvasTransform, IntRect, MonitorMapping, Point, rounded_i32};
use crate::render::crop_surface;
use crate::ui::chrome;

type SelectedCallback = Box<dyn Fn(Rc<ImageSurface>, IntRect, SelectionMode)>;
type CancelCallback = Box<dyn Fn()>;

/// What happens after the user finishes selecting a screen region.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum SelectionMode {
    /// Crop the region, autosave it, and open the editor without OCR.
    #[default]
    Snip,
    /// Crop the region, autosave it, open the editor, and run local OCR.
    ReadText,
}

impl SelectionMode {
    pub(crate) fn runs_ocr(self) -> bool {
        matches!(self, Self::ReadText)
    }
}

/// How logical monitor geometry maps to pixels in the captured root surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SelectionScaleMode {
    /// X11: multiply by each monitor's GDK scale factor.
    MonitorScaleFactor,
    /// Wayland: derive one uniform physical/logical scale from the full-desktop image.
    FitRootToLogicalMonitors,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct LogicalBounds {
    min_x: f64,
    min_y: f64,
    width: f64,
    height: f64,
}

fn logical_bounds(monitors: &[(f64, f64, f64, f64)]) -> Option<LogicalBounds> {
    let first = *monitors.first()?;
    let mut min_x = first.0;
    let mut min_y = first.1;
    let mut max_x = first.0 + first.2;
    let mut max_y = first.1 + first.3;
    for &(x, y, width, height) in monitors {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x + width);
        max_y = max_y.max(y + height);
    }
    let width = max_x - min_x;
    let height = max_y - min_y;
    if width <= 0.0 || height <= 0.0 || !width.is_finite() || !height.is_finite() {
        return None;
    }
    Some(LogicalBounds {
        min_x,
        min_y,
        width,
        height,
    })
}

fn fit_root_scale(root_width: i32, root_height: i32, bounds: LogicalBounds) -> Option<f64> {
    let root_width = f64::from(root_width);
    let root_height = f64::from(root_height);
    if root_width <= 0.0 || root_height <= 0.0 {
        return None;
    }
    let scale_x = root_width / bounds.width;
    let scale_y = root_height / bounds.height;
    if !scale_x.is_finite() || !scale_y.is_finite() || scale_x <= 0.0 || scale_y <= 0.0 {
        return None;
    }
    let largest = scale_x.max(scale_y);
    if (scale_x - scale_y).abs() / largest > 0.01 {
        return None;
    }
    Some(f64::midpoint(scale_x, scale_y))
}

fn mode_tooltip(mode: SelectionMode, selected: bool) -> &'static str {
    match (mode, selected) {
        (SelectionMode::Snip, true) => "Snip region (selected)",
        (SelectionMode::Snip, false) => "Snip region",
        (SelectionMode::ReadText, true) => "Read Text (selected)",
        (SelectionMode::ReadText, false) => "Read Text",
    }
}

fn mode_accessible_label(mode: SelectionMode, selected: bool) -> &'static str {
    match (mode, selected) {
        (SelectionMode::Snip, true) => "Snip region, selected",
        (SelectionMode::Snip, false) => "Snip region",
        (SelectionMode::ReadText, true) => "Read Text, selected",
        (SelectionMode::ReadText, false) => "Read Text",
    }
}

fn apply_mode_button(button: &gtk4::Button, mode: SelectionMode, active_mode: SelectionMode) {
    let selected = mode == active_mode;
    if selected {
        button.add_css_class("selection-active");
    } else {
        button.remove_css_class("selection-active");
    }
    button.set_tooltip_text(Some(mode_tooltip(mode, selected)));
    button.update_property(&[gtk4::accessible::Property::Label(mode_accessible_label(
        mode, selected,
    ))]);
}

// Selection overlay dimming and border geometry from DESIGN.md.
const SELECTION_SHADE_ALPHA: f64 = 0.55;
const SELECTION_BORDER_SHADOW_ALPHA: f64 = 0.65;
const SELECTION_BORDER_OUTER_WIDTH: f64 = 4.0;
const SELECTION_BORDER_INNER_WIDTH: f64 = 2.0;
// Sub-pixel drags do not render a selection rectangle.
const SELECTION_MIN_DRAG_EXTENT: f64 = 0.5;
// Pixel-size label placement matches the selection overlay reference.
const SELECTION_LABEL_FONT_SIZE: f64 = 14.0;
const SELECTION_LABEL_ABOVE_THRESHOLD: f64 = 22.0;
const SELECTION_LABEL_ABOVE_OFFSET: f64 = 8.0;
const SELECTION_LABEL_BELOW_OFFSET: f64 = 20.0;
const SELECTION_LABEL_HORIZONTAL_PADDING: f64 = 6.0;
// Tiny drags are treated as cancelled rather than producing unusable crops.
const MIN_SELECTION_PIXELS: i32 = 4;

struct SelectionController {
    root: Rc<ImageSurface>,
    windows: RefCell<Vec<gtk4::Window>>,
    mode: Cell<SelectionMode>,
    mode_buttons: RefCell<Vec<(gtk4::Button, gtk4::Button)>>,
    on_selected: RefCell<Option<SelectedCallback>>,
    on_cancel: RefCell<Option<CancelCallback>>,
    finished: Cell<bool>,
}

impl SelectionController {
    fn set_mode(&self, mode: SelectionMode) {
        self.mode.set(mode);
        self.sync_mode_buttons();
    }

    fn sync_mode_buttons(&self) {
        let active_mode = self.mode.get();
        let buttons = self.mode_buttons.borrow().clone();
        for (snip, read_text) in buttons {
            apply_mode_button(&snip, SelectionMode::Snip, active_mode);
            apply_mode_button(&read_text, SelectionMode::ReadText, active_mode);
        }
    }

    fn complete(self: &Rc<Self>, rect: IntRect) {
        if self.finished.replace(true) {
            return;
        }
        let callback = self.on_selected.borrow_mut().take();
        if let Some(callback) = callback {
            callback(Rc::clone(&self.root), rect, self.mode.get());
        }
        self.close_windows();
    }

    fn cancel(self: &Rc<Self>) {
        if self.finished.replace(true) {
            return;
        }
        let callback = self.on_cancel.borrow_mut().take();
        if let Some(callback) = callback {
            callback();
        }
        self.close_windows();
    }

    fn close_windows(&self) {
        self.mode_buttons.borrow_mut().clear();
        let windows: Vec<gtk4::Window> = self.windows.borrow_mut().drain(..).collect();
        for window in windows {
            window.close();
        }
    }
}

#[derive(Default)]
struct SelectionDrag {
    start: Option<Point>,
    current: Option<Point>,
}

fn draw_surface(cr: &cairo::Context, surface: &ImageSurface, transform: CanvasTransform) {
    let _ = cr.save();
    cr.translate(transform.offset_x(), transform.offset_y());
    cr.scale(transform.scale(), transform.scale());
    let _ = cr.set_source_surface(surface, 0.0, 0.0);
    let _ = cr.paint();
    let _ = cr.restore();
}

pub fn start_selection<F, G>(
    app: &gtk4::Application,
    root: ImageSurface,
    scale_mode: SelectionScaleMode,
    on_selected: F,
    on_cancel: G,
) where
    F: Fn(Rc<ImageSurface>, IntRect, SelectionMode) + 'static,
    G: Fn() + 'static,
{
    let controller = Rc::new(SelectionController {
        root: Rc::new(root),
        windows: RefCell::new(Vec::new()),
        mode: Cell::new(SelectionMode::default()),
        mode_buttons: RefCell::new(Vec::new()),
        on_selected: RefCell::new(Some(Box::new(on_selected))),
        on_cancel: RefCell::new(Some(Box::new(on_cancel))),
        finished: Cell::new(false),
    });

    let Some(display) = gdk::Display::default() else {
        controller.cancel();
        return;
    };
    let monitors = display.monitors();
    let monitor_count = monitors.n_items();
    if monitor_count == 0 {
        controller.cancel();
        return;
    }

    let monitor_geometries: Vec<(f64, f64, f64, f64)> = (0..monitor_count)
        .filter_map(|index| monitors.item(index).and_downcast::<gdk::Monitor>())
        .map(|monitor| {
            let geometry = monitor.geometry();
            (
                f64::from(geometry.x()),
                f64::from(geometry.y()),
                f64::from(geometry.width()),
                f64::from(geometry.height()),
            )
        })
        .collect();
    let fit_root = if scale_mode == SelectionScaleMode::FitRootToLogicalMonitors {
        logical_bounds(&monitor_geometries).and_then(|bounds| {
            fit_root_scale(controller.root.width(), controller.root.height(), bounds)
                .map(|scale| (bounds, scale))
        })
    } else {
        None
    };

    for index in 0..monitor_count {
        let Some(monitor) = monitors.item(index).and_downcast::<gdk::Monitor>() else {
            continue;
        };
        let geometry = monitor.geometry();
        let monitor_scale = f64::from(monitor.scale_factor());
        let (origin_x, origin_y, width, height, scale, default_width, default_height) =
            if let Some((bounds, fit_scale)) = fit_root {
                let x = (f64::from(geometry.x()) - bounds.min_x) * fit_scale;
                let y = (f64::from(geometry.y()) - bounds.min_y) * fit_scale;
                let w = f64::from(geometry.width()) * fit_scale;
                let h = f64::from(geometry.height()) * fit_scale;
                (x, y, w, h, fit_scale, geometry.width(), geometry.height())
            } else {
                let scale = monitor_scale.max(1.0);
                let x = f64::from(geometry.x()) * scale;
                let y = f64::from(geometry.y()) * scale;
                let w = f64::from(geometry.width()) * scale;
                let h = f64::from(geometry.height()) * scale;
                (x, y, w, h, scale, 0, 0)
            };
        let (Ok(origin_x), Ok(origin_y), Ok(width), Ok(height)) = (
            rounded_i32(origin_x),
            rounded_i32(origin_y),
            rounded_i32(width),
            rounded_i32(height),
        ) else {
            continue;
        };
        let (default_width, default_height) = if fit_root.is_some() {
            (default_width, default_height)
        } else {
            (width, height)
        };
        let Some(crop_rect) = IntRect::new(origin_x, origin_y, width, height)
            .and_then(|rect| rect.clamp_inside(controller.root.width(), controller.root.height()))
            .ok()
        else {
            continue;
        };
        let Ok(monitor_surface) = crop_surface(&controller.root, crop_rect) else {
            continue;
        };
        let Ok(mapping) =
            MonitorMapping::new(f64::from(crop_rect.x()), f64::from(crop_rect.y()), scale)
        else {
            continue;
        };
        let image = Rc::new(monitor_surface);
        let drag = Rc::new(RefCell::new(SelectionDrag::default()));

        let window = gtk4::Window::new();
        window.set_application(Some(app));
        window.set_decorated(false);
        window.set_title(Some("Snipdraft selection"));
        let area = gtk4::DrawingArea::new();
        area.set_hexpand(true);
        area.set_vexpand(true);
        area.set_focusable(true);
        area.update_property(&[gtk4::accessible::Property::Label(
            "Drag to select a screen region. Escape to cancel.",
        )]);
        let overlay = gtk4::Overlay::new();
        overlay.set_child(Some(&area));

        {
            let image = Rc::clone(&image);
            let drag = Rc::clone(&drag);
            area.set_draw_func(move |_area, cr, width, height| {
                if width <= 0 || height <= 0 {
                    return;
                }
                let Ok(transform) = CanvasTransform::fit(
                    f64::from(image.width()),
                    f64::from(image.height()),
                    f64::from(width),
                    f64::from(height),
                ) else {
                    return;
                };
                draw_surface(cr, &image, transform);
                cr.set_source_rgba(0.0, 0.0, 0.0, SELECTION_SHADE_ALPHA);
                let _ = cr.paint();

                let selection = {
                    let drag = drag.borrow();
                    drag.start.zip(drag.current)
                };
                if let Some((start, current)) = selection {
                    let x = start.x.min(current.x);
                    let y = start.y.min(current.y);
                    let w = (start.x - current.x).abs();
                    let h = (start.y - current.y).abs();
                    if w >= SELECTION_MIN_DRAG_EXTENT && h >= SELECTION_MIN_DRAG_EXTENT {
                        let _ = cr.save();
                        cr.rectangle(x, y, w, h);
                        cr.clip();
                        draw_surface(cr, &image, transform);
                        let _ = cr.restore();

                        cr.set_source_rgba(0.0, 0.0, 0.0, SELECTION_BORDER_SHADOW_ALPHA);
                        cr.set_line_width(SELECTION_BORDER_OUTER_WIDTH);
                        cr.rectangle(x, y, w, h);
                        let _ = cr.stroke();
                        cr.set_source_rgb(1.0, 1.0, 1.0);
                        cr.set_line_width(SELECTION_BORDER_INNER_WIDTH);
                        cr.rectangle(x, y, w, h);
                        let _ = cr.stroke();

                        let Ok(physical_w) = rounded_i32(w * mapping.scale()) else {
                            return;
                        };
                        let Ok(physical_h) = rounded_i32(h * mapping.scale()) else {
                            return;
                        };
                        let label = format!("{physical_w} x {physical_h}");
                        cr.set_source_rgb(1.0, 1.0, 1.0);
                        cr.set_font_size(SELECTION_LABEL_FONT_SIZE);
                        let text_y = if y >= SELECTION_LABEL_ABOVE_THRESHOLD {
                            y - SELECTION_LABEL_ABOVE_OFFSET
                        } else {
                            y + SELECTION_LABEL_BELOW_OFFSET
                        };
                        cr.move_to(x + SELECTION_LABEL_HORIZONTAL_PADDING, text_y);
                        let _ = cr.show_text(&label);
                    }
                }
            });
        };

        let toolbar = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
        toolbar.add_css_class("selection-toolbar");
        toolbar.set_halign(gtk4::Align::Center);
        toolbar.set_valign(gtk4::Align::Start);
        toolbar.set_margin_top(12);

        let snip = gtk4::Button::new();
        snip.add_css_class("selection-button");
        let snip_icon = gtk4::Image::from_icon_name("snipdraft-snip-symbolic");
        snip_icon.set_pixel_size(chrome::TOOLBAR_ICON_PIXEL_SIZE);
        snip.set_child(Some(&snip_icon));
        snip.set_size_request(44, 44);
        {
            let controller = Rc::clone(&controller);
            snip.connect_clicked(move |_| controller.set_mode(SelectionMode::Snip))
        };
        toolbar.append(&snip);

        let read_text = gtk4::Button::new();
        read_text.add_css_class("selection-button");
        let read_text_icon = gtk4::Image::from_icon_name("snipdraft-read-text-symbolic");
        read_text_icon.set_pixel_size(chrome::TOOLBAR_ICON_PIXEL_SIZE);
        read_text.set_child(Some(&read_text_icon));
        read_text.set_size_request(44, 44);
        {
            let controller = Rc::clone(&controller);
            read_text.connect_clicked(move |_| controller.set_mode(SelectionMode::ReadText))
        };
        toolbar.append(&read_text);

        controller
            .mode_buttons
            .borrow_mut()
            .push((snip.clone(), read_text.clone()));
        controller.sync_mode_buttons();

        let close = gtk4::Button::new();
        close.add_css_class("selection-button");
        let close_icon = gtk4::Image::from_icon_name("snipdraft-close-symbolic");
        close_icon.set_pixel_size(chrome::TOOLBAR_ICON_PIXEL_SIZE);
        close.set_child(Some(&close_icon));
        close.set_size_request(44, 44);
        close.set_tooltip_text(Some("Cancel capture (Esc)"));
        close.update_property(&[gtk4::accessible::Property::Label("Cancel capture")]);
        {
            let controller = Rc::clone(&controller);
            close.connect_clicked(move |_| controller.cancel())
        };
        toolbar.append(&close);

        overlay.add_overlay(&toolbar);
        window.set_child(Some(&overlay));

        let gesture = gtk4::GestureDrag::new();
        {
            let drag = Rc::clone(&drag);
            let area = area.clone();
            gesture.connect_drag_begin(move |_gesture, x, y| {
                let mut drag = drag.borrow_mut();
                drag.start = Some(Point { x, y });
                drag.current = Some(Point { x, y });
                drop(drag);
                area.queue_draw();
            })
        };
        {
            let drag = Rc::clone(&drag);
            let area = area.clone();
            gesture.connect_drag_update(move |_gesture, offset_x, offset_y| {
                let start = drag.borrow().start;
                if let Some(start) = start {
                    let mut drag = drag.borrow_mut();
                    drag.current = Some(Point {
                        x: start.x + offset_x,
                        y: start.y + offset_y,
                    });
                }
                area.queue_draw();
            })
        };
        {
            let drag = Rc::clone(&drag);
            let controller = Rc::clone(&controller);
            let area = area.clone();
            gesture.connect_drag_end(move |_gesture, offset_x, offset_y| {
                let start = drag.borrow().start;
                let Some(start) = start else {
                    return;
                };
                let current = Point {
                    x: start.x + offset_x,
                    y: start.y + offset_y,
                };
                if let (Ok(root_start), Ok(root_end)) =
                    (mapping.local_to_root(start), mapping.local_to_root(current))
                    && let Ok(rect) = IntRect::from_drag(root_start, root_end)
                    && rect.width() >= MIN_SELECTION_PIXELS
                    && rect.height() >= MIN_SELECTION_PIXELS
                {
                    controller.complete(rect);
                    return;
                }
                let mut drag = drag.borrow_mut();
                drag.start = None;
                drag.current = None;
                drop(drag);
                area.queue_draw();
            })
        };
        area.add_controller(gesture);

        let click = gtk4::GestureClick::new();
        click.set_button(3);
        {
            let controller = Rc::clone(&controller);
            click.connect_pressed(move |_gesture, _n_press, _x, _y| {
                controller.cancel();
            })
        };
        area.add_controller(click);

        let keys = gtk4::EventControllerKey::new();
        {
            let controller = Rc::clone(&controller);
            keys.connect_key_pressed(move |_controller, key, _keycode, _state| {
                if key == gdk::Key::Escape {
                    controller.cancel();
                    gtk4::glib::Propagation::Stop
                } else {
                    gtk4::glib::Propagation::Proceed
                }
            })
        };
        window.add_controller(keys);

        window.set_default_size(default_width.max(1), default_height.max(1));
        window.fullscreen_on_monitor(&monitor);
        window.present();
        area.grab_focus();
        controller.windows.borrow_mut().push(window);
    }

    if controller.windows.borrow().is_empty() {
        controller.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_mode_defaults_to_snip_and_only_read_text_requests_ocr() {
        assert_eq!(SelectionMode::default(), SelectionMode::Snip);
        assert!(!SelectionMode::Snip.runs_ocr());
        assert!(SelectionMode::ReadText.runs_ocr());
    }

    #[test]
    fn mode_control_labels_describe_selected_state() {
        assert_eq!(
            mode_tooltip(SelectionMode::Snip, true),
            "Snip region (selected)"
        );
        assert_eq!(mode_tooltip(SelectionMode::Snip, false), "Snip region");
        assert_eq!(
            mode_tooltip(SelectionMode::ReadText, true),
            "Read Text (selected)"
        );
        assert_eq!(mode_tooltip(SelectionMode::ReadText, false), "Read Text");
        assert_eq!(
            mode_accessible_label(SelectionMode::Snip, true),
            "Snip region, selected"
        );
        assert_eq!(
            mode_accessible_label(SelectionMode::Snip, false),
            "Snip region"
        );
        assert_eq!(
            mode_accessible_label(SelectionMode::ReadText, true),
            "Read Text, selected"
        );
        assert_eq!(
            mode_accessible_label(SelectionMode::ReadText, false),
            "Read Text"
        );
    }

    #[test]
    fn fit_root_scale_handles_fractional_wayland_scale() {
        let bounds = logical_bounds(&[(0.0, 0.0, 1600.0, 1000.0)]).unwrap();
        assert_eq!(fit_root_scale(2560, 1600, bounds), Some(1.6));
    }

    #[test]
    fn fit_root_scale_handles_integer_hidpi_and_offsets() {
        let bounds = logical_bounds(&[(0.0, 0.0, 800.0, 600.0)]).unwrap();
        assert_eq!(fit_root_scale(1600, 1200, bounds), Some(2.0));

        let offset_bounds =
            logical_bounds(&[(-800.0, 0.0, 800.0, 600.0), (0.0, 0.0, 800.0, 600.0)]).unwrap();
        assert_eq!(offset_bounds.min_x, -800.0);
        assert_eq!(offset_bounds.width, 1600.0);
        assert_eq!(fit_root_scale(3200, 1200, offset_bounds), Some(2.0));
    }

    #[test]
    fn fit_root_scale_rejects_non_uniform_layout() {
        let bounds = logical_bounds(&[(0.0, 0.0, 1600.0, 1000.0)]).unwrap();
        let mismatched = LogicalBounds {
            min_x: 0.0,
            min_y: 0.0,
            width: 1600.0,
            height: 1200.0,
        };
        assert_eq!(fit_root_scale(2560, 1600, mismatched), None);
        assert_eq!(fit_root_scale(0, 1600, bounds), None);
        assert_eq!(logical_bounds(&[]), None);
    }
}
