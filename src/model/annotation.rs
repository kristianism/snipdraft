use std::f64::consts::PI;

use crate::model::geometry::{IntRect, Point};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Pen,
    Rectangle,
    Arrow,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

impl Color {
    pub const RED: Self = Self {
        r: 217.0 / 255.0,
        g: 48.0 / 255.0,
        b: 37.0 / 255.0,
        a: 1.0,
    };
}

impl Default for Color {
    fn default() -> Self {
        Self::RED
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Annotation {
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
    pub fn is_committable(&self) -> bool {
        match self {
            Self::Stroke { points, width, .. } => {
                points.len() >= 2
                    && width.is_finite()
                    && *width > 0.0
                    && points
                        .iter()
                        .all(|point| point.x.is_finite() && point.y.is_finite())
            }
            Self::Rectangle { rect, width, .. } => {
                rect.width > 0 && rect.height > 0 && width.is_finite() && *width > 0.0
            }
            Self::Arrow {
                start, end, width, ..
            } => {
                width.is_finite()
                    && *width > 0.0
                    && start.x.is_finite()
                    && start.y.is_finite()
                    && end.x.is_finite()
                    && end.y.is_finite()
                    && ((end.x - start.x).powi(2) + (end.y - start.y).powi(2)).sqrt() > f64::EPSILON
            }
        }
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
