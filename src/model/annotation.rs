//! Drawing tools, colors, annotations, and their validation errors.

use std::f64::consts::PI;

use thiserror::Error;

use crate::model::geometry::{IntRect, Point};

/// Annotation tool selected in the editor toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    /// Freehand stroke.
    Pen,
    /// Rectangle outline.
    Rectangle,
    /// Axis-aligned ellipse outline inscribed in a drag rectangle.
    Ellipse,
    /// Straight two-point line.
    Line,
    /// Straight arrow with a two-segment head.
    Arrow,
}

/// Failure to construct a valid color or annotation.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AnnotationError {
    /// A color component was non-finite or outside `0..=1`.
    #[error("color components must be finite and in the range 0..=1")]
    InvalidColor,
    /// Annotation width was non-finite or not positive.
    #[error("annotation width must be finite and positive")]
    InvalidWidth,
    /// One or more annotation coordinates were non-finite.
    #[error("annotation points must be finite")]
    NonFinitePoint,
    /// A stroke had fewer than two points.
    #[error("a stroke needs at least two points")]
    TooFewPoints,
    /// A line had identical endpoints.
    #[error("a line needs two distinct endpoints")]
    ZeroLengthLine,
    /// An arrow had identical endpoints.
    #[error("an arrow needs two distinct endpoints")]
    ZeroLengthArrow,
}

/// Validated RGBA color with finite components in `0..=1`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    r: f64,
    g: f64,
    b: f64,
    a: f64,
}

impl Color {
    /// Default red annotation color.
    pub const RED: Self = Self {
        r: 217.0 / 255.0,
        g: 48.0 / 255.0,
        b: 37.0 / 255.0,
        a: 1.0,
    };

    /// Amber annotation color for use over light and dark captures.
    pub const AMBER: Self = Self {
        r: 184.0 / 255.0,
        g: 110.0 / 255.0,
        b: 0.0,
        a: 1.0,
    };

    /// Green annotation color for use over light and dark captures.
    pub const GREEN: Self = Self {
        r: 30.0 / 255.0,
        g: 142.0 / 255.0,
        b: 79.0 / 255.0,
        a: 1.0,
    };

    /// Blue annotation color for use over light and dark captures.
    pub const BLUE: Self = Self {
        r: 31.0 / 255.0,
        g: 111.0 / 255.0,
        b: 235.0 / 255.0,
        a: 1.0,
    };

    /// Purple annotation color for use over light and dark captures.
    pub const PURPLE: Self = Self {
        r: 154.0 / 255.0,
        g: 79.0 / 255.0,
        b: 208.0 / 255.0,
        a: 1.0,
    };

    /// Editor annotation palette in toolbar order; red is the default.
    pub const PALETTE: [Self; 5] = [
        Self::RED,
        Self::AMBER,
        Self::GREEN,
        Self::BLUE,
        Self::PURPLE,
    ];

    /// Creates a color from finite red, green, blue, and alpha components.
    ///
    /// # Errors
    ///
    /// Returns [`AnnotationError::InvalidColor`] when any component is
    /// non-finite or outside `0..=1`.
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

    /// Returns the red component.
    #[must_use]
    pub fn r(&self) -> f64 {
        self.r
    }

    /// Returns the green component.
    #[must_use]
    pub fn g(&self) -> f64 {
        self.g
    }

    /// Returns the blue component.
    #[must_use]
    pub fn b(&self) -> f64 {
        self.b
    }

    /// Returns the alpha component.
    #[must_use]
    pub fn a(&self) -> f64 {
        self.a
    }
}

impl Default for Color {
    fn default() -> Self {
        Self::RED
    }
}

/// Validated, immutable annotation ready for rendering or commit.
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
    Ellipse {
        rect: IntRect,
        color: Color,
        width: f64,
    },
    Line {
        start: Point,
        end: Point,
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
    /// Default annotation stroke width in image pixels.
    pub const DEFAULT_WIDTH: f64 = 3.0;

    /// Creates a freehand stroke annotation from at least two finite points.
    ///
    /// # Errors
    ///
    /// Returns [`AnnotationError::TooFewPoints`] for fewer than two points,
    /// [`AnnotationError::NonFinitePoint`] for non-finite coordinates, or
    /// [`AnnotationError::InvalidWidth`] for a non-positive or non-finite width.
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

    /// Creates a rectangle annotation for an already validated rectangle.
    ///
    /// # Errors
    ///
    /// Returns [`AnnotationError::InvalidWidth`] for a non-positive or
    /// non-finite width.
    pub fn rectangle(rect: IntRect, color: Color, width: f64) -> Result<Self, AnnotationError> {
        validate_width(width)?;
        Ok(Self {
            kind: AnnotationKind::Rectangle { rect, color, width },
        })
    }

    /// Creates an ellipse annotation inscribed in an already validated rectangle.
    ///
    /// # Errors
    ///
    /// Returns [`AnnotationError::InvalidWidth`] for a non-positive or
    /// non-finite width.
    pub fn ellipse(rect: IntRect, color: Color, width: f64) -> Result<Self, AnnotationError> {
        validate_width(width)?;
        Ok(Self {
            kind: AnnotationKind::Ellipse { rect, color, width },
        })
    }

    /// Creates a straight line annotation with distinct finite endpoints.
    ///
    /// # Errors
    ///
    /// Returns [`AnnotationError::InvalidWidth`] for an invalid width,
    /// [`AnnotationError::NonFinitePoint`] for non-finite coordinates, or
    /// [`AnnotationError::ZeroLengthLine`] for identical endpoints.
    pub fn line(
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
            return Err(AnnotationError::ZeroLengthLine);
        }
        Ok(Self {
            kind: AnnotationKind::Line {
                start,
                end,
                color,
                width,
            },
        })
    }

    /// Creates an arrow annotation with distinct finite endpoints.
    ///
    /// # Errors
    ///
    /// Returns [`AnnotationError::InvalidWidth`] for an invalid width,
    /// [`AnnotationError::NonFinitePoint`] for non-finite coordinates, or
    /// [`AnnotationError::ZeroLengthArrow`] for identical endpoints.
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

/// Returns the two arrow-head wing endpoints for an arrow from `start` to `end`.
///
/// A zero-length arrow returns the same endpoint twice, and `stroke_width`
/// controls the minimum head length.
#[must_use]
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
