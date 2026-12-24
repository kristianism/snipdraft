use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk4::prelude::*;

use crate::model::annotation::{Annotation, Color, Tool};
use crate::model::document::Document;
use crate::model::geometry::{CanvasTransform, IntRect, Point};
use crate::ocr::selection::TextSelection;
use crate::render::draw_annotations;

#[derive(Default)]
struct EditorDrag {
    start_widget: Option<Point>,
    start_image: Option<Point>,
    current_image: Option<Point>,
    points: Vec<Point>,
    text_mode: bool,
}

impl EditorDrag {
    fn reset(&mut self) {
        self.start_widget = None;
        self.start_image = None;
        self.current_image = None;
        self.points.clear();
        self.text_mode = false;
    }

    fn annotation_for(&self, tool: Tool) -> Option<Annotation> {
        if self.text_mode {
            return None;
        }
        let start = self.start_image?;
        let end = self.current_image.unwrap_or(start);
        match tool {
            Tool::Pen => {
                if self.points.len() < 2 {
                    return None;
                }
                Some(Annotation::Stroke {
                    points: self.points.clone(),
                    color: Color::RED,
                    width: 3.0,
                })
            }
            Tool::Rectangle => {
                IntRect::from_drag(start, end)
                    .ok()
                    .map(|rect| Annotation::Rectangle {
                        rect,
                        color: Color::RED,
                        width: 3.0,
                    })
            }
            Tool::Arrow => {
                let dx = end.x - start.x;
                let dy = end.y - start.y;
                if dx.hypot(dy) <= f64::EPSILON {
                    return None;
                }
                Some(Annotation::Arrow {
                    start,
                    end,
                    color: Color::RED,
                    width: 3.0,
                })
            }
        }
    }
}

fn image_point(
    document: &Document,
    area: &gtk4::DrawingArea,
    widget_point: Point,
) -> Option<Point> {
    let transform = CanvasTransform::fit(
        f64::from(document.surface().width()),
        f64::from(document.surface().height()),
        f64::from(area.width()),
        f64::from(area.height()),
    )
    .ok()?;
    transform.widget_to_image(widget_point).ok()
}

pub fn build_canvas(
    document: Rc<RefCell<Document>>,
    tool: Rc<Cell<Tool>>,
    text_selection: Rc<RefCell<Option<TextSelection>>>,
    on_change: Rc<dyn Fn()>,
) -> gtk4::DrawingArea {
    let area = gtk4::DrawingArea::new();
    area.set_hexpand(true);
    area.set_vexpand(true);
    area.set_focusable(true);
    area.set_size_request(320, 240);

    let drag = Rc::new(RefCell::new(EditorDrag::default()));

    {
        let document = document.clone();
        let tool = tool.clone();
        let text_selection = text_selection.clone();
        let drag = drag.clone();
        area.set_draw_func(move |_area, cr, width, height| {
            if width <= 0 || height <= 0 {
                return;
            }
            let document = document.borrow();
            let image = document.surface();
            let Ok(transform) = CanvasTransform::fit(
                f64::from(image.width()),
                f64::from(image.height()),
                f64::from(width),
                f64::from(height),
            ) else {
                return;
            };
            cr.set_source_rgb(32.0 / 255.0, 32.0 / 255.0, 32.0 / 255.0);
            let _ = cr.paint();
            let _ = cr.save();
            cr.translate(transform.offset_x, transform.offset_y);
            cr.scale(transform.scale, transform.scale);
            let _ = cr.set_source_surface(image, 0.0, 0.0);
            let _ = cr.paint();
            let mut annotations = document.annotations().to_vec();
            if let Some(preview) = drag.borrow().annotation_for(tool.get()) {
                annotations.push(preview);
            }
            let _ = draw_annotations(cr, &annotations);
            if let Some(selection) = text_selection.borrow().as_ref() {
                for (index, line) in selection.lines().iter().enumerate() {
                    let rect = line.bounds;
                    let selected = selection.is_selected(index);
                    let (fill_alpha, stroke_alpha, line_width) = if selected {
                        (0.32, 0.95, 2.0)
                    } else {
                        (0.10, 0.55, 1.0)
                    };
                    cr.set_source_rgba(76.0 / 255.0, 194.0 / 255.0, 1.0, fill_alpha);
                    cr.rectangle(
                        f64::from(rect.x),
                        f64::from(rect.y),
                        f64::from(rect.width),
                        f64::from(rect.height),
                    );
                    let _ = cr.fill();
                    cr.set_source_rgba(76.0 / 255.0, 194.0 / 255.0, 1.0, stroke_alpha);
                    cr.set_line_width(line_width);
                    cr.rectangle(
                        f64::from(rect.x),
                        f64::from(rect.y),
                        f64::from(rect.width),
                        f64::from(rect.height),
                    );
                    let _ = cr.stroke();
                }
            }
            let _ = cr.restore();
        });
    }

    let gesture = gtk4::GestureDrag::new();
    {
        let document = document.clone();
        let drag = drag.clone();
        let text_selection = text_selection.clone();
        let area = area.clone();
        gesture.connect_drag_begin(move |_gesture, x, y| {
            let doc = document.borrow();
            let current_widget = Point { x, y };
            let image = image_point(&doc, &area, current_widget);
            drop(doc);
            let text_mode = text_selection.borrow().is_some();
            let mut drag = drag.borrow_mut();
            drag.reset();
            drag.text_mode = text_mode;
            drag.start_widget = Some(current_widget);
            drag.start_image = image;
            drag.current_image = image;
            if let Some(image) = image {
                drag.points.push(image);
            }
            drop(drag);
            area.queue_draw();
        });
    }
    {
        let document = document.clone();
        let drag = drag.clone();
        let tool = tool.clone();
        let text_selection = text_selection.clone();
        let on_change = on_change.clone();
        let area = area.clone();
        gesture.connect_drag_update(move |_gesture, offset_x, offset_y| {
            let start_widget = drag.borrow().start_widget;
            let Some(start_widget) = start_widget else {
                return;
            };
            let current_widget = Point {
                x: start_widget.x + offset_x,
                y: start_widget.y + offset_y,
            };
            let image = {
                let doc = document.borrow();
                image_point(&doc, &area, current_widget)
            };
            let (text_mode, start_image) = {
                let drag = drag.borrow();
                (drag.text_mode, drag.start_image)
            };
            if text_mode {
                if let (Some(start), Some(end)) = (start_image, image)
                    && let Ok(rect) = IntRect::from_drag(start, end)
                {
                    let changed = {
                        let mut state = text_selection.borrow_mut();
                        let Some(selection) = state.as_mut() else {
                            return;
                        };
                        let before = selection.selected_text();
                        selection.clear();
                        selection.select_intersecting(rect);
                        selection.selected_text() != before
                    };
                    if changed {
                        on_change();
                    }
                }
                let mut drag = drag.borrow_mut();
                drag.current_image = image;
                drop(drag);
                area.queue_draw();
                return;
            }
            let mut drag = drag.borrow_mut();
            drag.current_image = image;
            if tool.get() == Tool::Pen
                && let Some(image) = image
                && drag.points.last().copied() != Some(image)
            {
                drag.points.push(image);
            }
            drop(drag);
            area.queue_draw();
        });
    }
    {
        let document = document.clone();
        let tool = tool.clone();
        let drag = drag.clone();
        let text_selection = text_selection.clone();
        let area = area.clone();
        let on_change = on_change.clone();
        gesture.connect_drag_end(move |_gesture, offset_x, offset_y| {
            let start_widget = drag.borrow().start_widget;
            let Some(start_widget) = start_widget else {
                return;
            };
            let current_widget = Point {
                x: start_widget.x + offset_x,
                y: start_widget.y + offset_y,
            };
            let image = {
                let doc = document.borrow();
                image_point(&doc, &area, current_widget)
            };
            let (text_mode, start_image) = {
                let drag = drag.borrow();
                (drag.text_mode, drag.start_image)
            };
            if text_mode {
                drag.borrow_mut().reset();
                let changed = if let (Some(start), Some(end)) = (start_image, image) {
                    let mut state = text_selection.borrow_mut();
                    if let Some(selection) = state.as_mut() {
                        if (end.x - start.x).abs() < 3.0 && (end.y - start.y).abs() < 3.0 {
                            if let Some(index) = selection.line_at(end) {
                                selection.toggle(index);
                                true
                            } else {
                                let had = selection.selected_count() > 0;
                                selection.clear();
                                had
                            }
                        } else if let Ok(rect) = IntRect::from_drag(start, end) {
                            let before = selection.selected_text();
                            selection.clear();
                            selection.select_intersecting(rect);
                            selection.selected_text() != before
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                } else {
                    false
                };
                if changed {
                    on_change();
                }
                area.queue_draw();
                return;
            }
            let mut drag = drag.borrow_mut();
            drag.current_image = image;
            if tool.get() == Tool::Pen
                && let Some(image) = image
                && drag.points.last().copied() != Some(image)
            {
                drag.points.push(image);
            }
            let annotation = drag.annotation_for(tool.get());
            drag.reset();
            drop(drag);
            if let Some(annotation) = annotation {
                document.borrow_mut().add_annotation(annotation);
                on_change();
            }
            area.queue_draw();
        });
    }
    area.add_controller(gesture);
    area
}
