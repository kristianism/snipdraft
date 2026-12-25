use std::f64::consts::PI;

use thiserror::Error;

use crate::model::geometry::{IntRect, Point};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Pen,
    Rectangle,
    Arrow,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum AnnotationError {
    #[error("color components must be finite and in the range 0..=1")]
    InvalidColor,
    #[error("annotation width must be finite and positive")]
    InvalidWidth,
    #[error("annotation points must be finite")]
    NonFinitePoint,
    #[error("a stroke needs at least two points")]
    TooFewPoints,
    #[error("an arrow needs two distinct endpoints")]
    ZeroLengthArrow,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    r: f64,
    g: f64,
    b: f64,
    a: f64,
}

impl Color {
    pub const RED: Self = Self {
        r: 217.0 / 255.0,
        g: 48.0 / 255.0,
        b: 37.0 / 255.0,
        a: 1.0,
    };

    pub fn new(r: f64, g: f64, b: f64, a: f64) -> Result<Self, AnnotationError> {
        if [r, g, b, a]
            .iter()
            .all(|component| component.is_finite() && (0.0..=1.0).contains(component))
        {
            Ok(Self { r, g, b, a })
        } else {
            Err(AnnotationError::InvalidColor)
        }
    }

    pub fn r(&self) -> f64 {
        self.r
    }

    pub fn g(&self) -> f64 {
        self.g
    }

    pub fn b(&self) -> f64 {
        self.b
    }

    pub fn a(&self) -> f64 {
        self.a
    }
}

impl Default for Color {
    fn default() -> Self {
        Self::RED
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Annotation {
    kind: AnnotationKind,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum AnnotationKind {
    Stroke {
        points: Vec<Point>,
        color: Color,
        width: f64,
    },
    Rectangle {
        rect: IntRect,
        color: Color,
        width: f64,
    },
    Arrow {
        start: Point,
        end: Point,
        color: Color,
        width: f64,
    },
}

impl Annotation {
    pub fn stroke(points: Vec<Point>, color: Color, width: f64) -> Result<Self, AnnotationError> {
        if points.len() < 2 {
            return Err(AnnotationError::TooFewPoints);
        }
        if points
            .iter()
            .any(|point| !point.x.is_finite() || !point.y.is_finite())
        {
            return Err(AnnotationError::NonFinitePoint);
        }
        validate_width(width)?;
        Ok(Self {
            kind: AnnotationKind::Stroke {
                points,
                color,
                width,
            },
        })
    }

    pub fn rectangle(rect: IntRect, color: Color, width: f64) -> Result<Self, AnnotationError> {
        validate_width(width)?;
        Ok(Self {
            kind: AnnotationKind::Rectangle { rect, color, width },
        })
    }

    pub fn arrow(
        start: Point,
        end: Point,
        color: Color,
        width: f64,
    ) -> Result<Self, AnnotationError> {
        validate_width(width)?;
        if !start.x.is_finite() || !start.y.is_finite() || !end.x.is_finite() || !end.y.is_finite()
        {
            return Err(AnnotationError::NonFinitePoint);
        }
        let dx = end.x - start.x;
        let dy = end.y - start.y;
        if dx.hypot(dy) <= f64::EPSILON {
            return Err(AnnotationError::ZeroLengthArrow);
        }
        Ok(Self {
            kind: AnnotationKind::Arrow {
                start,
                end,
                color,
                width,
            },
        })
    }

    pub(crate) fn kind(&self) -> &AnnotationKind {
        &self.kind
    }
}

fn validate_width(width: f64) -> Result<(), AnnotationError> {
    if width.is_finite() && width > 0.0 {
        Ok(())
    } else {
        Err(AnnotationError::InvalidWidth)
    }
}

pub fn arrow_head_points(start: Point, end: Point, stroke_width: f64) -> [Point; 2] {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    if dx.hypot(dy) <= f64::EPSILON {
        return [end, end];
    }
    let angle = dy.atan2(dx);
    let back = angle + PI;
    let spread = PI / 6.0;
    let head_length = (stroke_width * 4.0).max(10.0);
    let p1 = Point {
        x: end.x + head_length * (back + spread).cos(),
        y: end.y + head_length * (back + spread).sin(),
    };
    let p2 = Point {
        x: end.x + head_length * (back - spread).cos(),
        y: end.y + head_length * (back - spread).sin(),
    };
    [p1, p2]
}
