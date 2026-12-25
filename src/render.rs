use thiserror::Error;

use crate::model::annotation::{Annotation, AnnotationKind, arrow_head_points};
use crate::model::geometry::{GeometryError, IntRect};

#[derive(Debug, Error)]
pub enum RenderError {
    #[error("{0}")]
    Geometry(#[from] GeometryError),
    #[error("Cairo operation failed: {0}")]
    Cairo(#[source] cairo::Error),
    #[error("PNG encoding failed: {0}")]
    Encode(#[source] cairo::IoError),
}

impl From<cairo::Error> for RenderError {
    fn from(error: cairo::Error) -> Self {
        Self::Cairo(error)
    }
}

pub fn crop_surface(
    src: &cairo::ImageSurface,
    rect: IntRect,
) -> Result<cairo::ImageSurface, RenderError> {
    rect.ensure_inside(src.width(), src.height())?;
    src.flush();
    let out = cairo::ImageSurface::create(cairo::Format::ARgb32, rect.width(), rect.height())?;
    {
        let cr = cairo::Context::new(&out)?;
        cr.set_source_surface(src, -f64::from(rect.x()), -f64::from(rect.y()))?;
        cr.paint()?;
    }
    out.flush();
    Ok(out)
}

pub fn render_document(
    original: &cairo::ImageSurface,
    annotations: &[Annotation],
) -> Result<cairo::ImageSurface, RenderError> {
    original.flush();
    let out =
        cairo::ImageSurface::create(cairo::Format::ARgb32, original.width(), original.height())?;
    {
        let cr = cairo::Context::new(&out)?;
        cr.set_source_surface(original, 0.0, 0.0)?;
        cr.paint()?;
        draw_annotations(&cr, annotations)?;
    }
    out.flush();
    Ok(out)
}

pub fn draw_annotations(
    cr: &cairo::Context,
    annotations: &[Annotation],
) -> Result<(), RenderError> {
    for annotation in annotations {
        draw_annotation(cr, annotation)?;
    }
    Ok(())
}

fn draw_annotation(cr: &cairo::Context, annotation: &Annotation) -> Result<(), RenderError> {
    match annotation.kind() {
        AnnotationKind::Stroke {
            points,
            color,
            width,
        } => {
            if points.len() < 2 {
                return Ok(());
            }
            cr.set_source_rgba(color.r(), color.g(), color.b(), color.a());
            cr.set_line_width(*width);
            cr.set_line_cap(cairo::LineCap::Round);
            cr.set_line_join(cairo::LineJoin::Round);
            cr.move_to(points[0].x, points[0].y);
            for point in &points[1..] {
                cr.line_to(point.x, point.y);
            }
            cr.stroke()?;
        }
        AnnotationKind::Rectangle { rect, color, width } => {
            cr.set_source_rgba(color.r(), color.g(), color.b(), color.a());
            cr.set_line_width(*width);
            cr.set_line_join(cairo::LineJoin::Round);
            cr.rectangle(
                f64::from(rect.x()),
                f64::from(rect.y()),
                f64::from(rect.width()),
                f64::from(rect.height()),
            );
            cr.stroke()?;
        }
        AnnotationKind::Arrow {
            start,
            end,
            color,
            width,
        } => {
            cr.set_source_rgba(color.r(), color.g(), color.b(), color.a());
            cr.set_line_width(*width);
            cr.set_line_cap(cairo::LineCap::Round);
            cr.set_line_join(cairo::LineJoin::Round);
            cr.move_to(start.x, start.y);
            cr.line_to(end.x, end.y);
            cr.stroke()?;
            let [head_a, head_b] = arrow_head_points(*start, *end, *width);
            cr.move_to(head_a.x, head_a.y);
            cr.line_to(end.x, end.y);
            cr.line_to(head_b.x, head_b.y);
            cr.stroke()?;
        }
    }
    Ok(())
}
