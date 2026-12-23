use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk4::prelude::*;

use crate::model::annotation::{Annotation, Color, Tool};
use crate::model::document::Document;
use crate::model::geometry::{CanvasTransform, IntRect, Point};
use crate::render::draw_annotations;

#[derive(Default)]
struct EditorDrag {
    start_widget: Option<Point>,
    start_image: Option<Point>,
    current_image: Option<Point>,
    points: Vec<Point>,
}

impl EditorDrag {
    fn reset(&mut self) {
        self.start_widget = None;
        self.start_image = None;
        self.current_image = None;
        self.points.clear();
    }

    fn annotation_for(&self, tool: Tool) -> Option<Annotation> {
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
    highlight: Rc<RefCell<Option<IntRect>>>,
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
        let highlight = highlight.clone();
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
            cr.set_source_rgba(0.13, 0.13, 0.13, 1.0);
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
            if let Some(rect) = *highlight.borrow() {
                cr.set_source_rgba(0.21, 0.52, 0.89, 0.35);
                cr.rectangle(
                    f64::from(rect.x),
                    f64::from(rect.y),
                    f64::from(rect.width),
                    f64::from(rect.height),
                );
                let _ = cr.fill();
                cr.set_source_rgba(0.21, 0.52, 0.89, 0.9);
                cr.set_line_width(2.0);
                cr.rectangle(
                    f64::from(rect.x),
                    f64::from(rect.y),
                    f64::from(rect.width),
                    f64::from(rect.height),
                );
                let _ = cr.stroke();
            }
            let _ = cr.restore();
        });
    }

    let gesture = gtk4::GestureDrag::new();
    {
        let document = document.clone();
        let drag = drag.clone();
        let area = area.clone();
        gesture.connect_drag_begin(move |_gesture, x, y| {
            let doc = document.borrow();
            let current_widget = Point { x, y };
            let image = image_point(&doc, &area, current_widget);
            drop(doc);
            let mut drag = drag.borrow_mut();
            drag.reset();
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
        let area = area.clone();
        let on_change = on_change.clone();
        gesture.connect_drag_end(move |_gesture, offset_x, offset_y| {
            let start_widget = drag.borrow().start_widget;
            if let Some(start_widget) = start_widget {
                let current_widget = Point {
                    x: start_widget.x + offset_x,
                    y: start_widget.y + offset_y,
                };
                let image = {
                    let doc = document.borrow();
                    image_point(&doc, &area, current_widget)
                };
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
            }
            area.queue_draw();
        });
    }
    area.add_controller(gesture);
    area
}
