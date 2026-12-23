use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum GeometryError {
    #[error("coordinates must be finite")]
    NonFinite,
    #[error("rectangle width and height must be positive")]
    Empty,
    #[error("rectangle must be inside the image")]
    OutOfBounds,
    #[error("image and canvas dimensions must be positive")]
    InvalidDimensions,
}

impl IntRect {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Result<Self, GeometryError> {
        if width <= 0 || height <= 0 {
            return Err(GeometryError::Empty);
        }
        Ok(Self {
            x,
            y,
            width,
            height,
        })
    }

    pub fn from_drag(start: Point, end: Point) -> Result<Self, GeometryError> {
        if !start.x.is_finite() || !start.y.is_finite() || !end.x.is_finite() || !end.y.is_finite()
        {
            return Err(GeometryError::NonFinite);
        }
        let x1 = rounded_coordinate(start.x)?;
        let y1 = rounded_coordinate(start.y)?;
        let x2 = rounded_coordinate(end.x)?;
        let y2 = rounded_coordinate(end.y)?;
        let x = x1.min(x2);
        let y = y1.min(y2);
        let width = i64::from(x2) - i64::from(x1);
        let height = i64::from(y2) - i64::from(y1);
        let width = width.abs();
        let height = height.abs();
        if width > i64::from(i32::MAX) || height > i64::from(i32::MAX) {
            return Err(GeometryError::OutOfBounds);
        }
        Self::new(x, y, width as i32, height as i32)
    }

    pub fn clamp_inside(self, max_width: i32, max_height: i32) -> Result<Self, GeometryError> {
        if max_width <= 0 || max_height <= 0 {
            return Err(GeometryError::InvalidDimensions);
        }
        if self.width <= 0 || self.height <= 0 {
            return Err(GeometryError::Empty);
        }
        let x1 = i64::from(self.x).max(0);
        let y1 = i64::from(self.y).max(0);
        let x2 = (i64::from(self.x) + i64::from(self.width)).min(i64::from(max_width));
        let y2 = (i64::from(self.y) + i64::from(self.height)).min(i64::from(max_height));
        if x2 <= x1 || y2 <= y1 {
            return Err(GeometryError::OutOfBounds);
        }
        Ok(Self {
            x: x1 as i32,
            y: y1 as i32,
            width: (x2 - x1) as i32,
            height: (y2 - y1) as i32,
        })
    }

    pub fn ensure_inside(self, image_width: i32, image_height: i32) -> Result<(), GeometryError> {
        if image_width <= 0 || image_height <= 0 {
            return Err(GeometryError::InvalidDimensions);
        }
        if self.width <= 0 || self.height <= 0 {
            return Err(GeometryError::Empty);
        }
        if self.x < 0 || self.y < 0 {
            return Err(GeometryError::OutOfBounds);
        }
        let right = i64::from(self.x) + i64::from(self.width);
        let bottom = i64::from(self.y) + i64::from(self.height);
        if right > i64::from(image_width) || bottom > i64::from(image_height) {
            return Err(GeometryError::OutOfBounds);
        }
        Ok(())
    }
}

fn rounded_coordinate(value: f64) -> Result<i32, GeometryError> {
    let rounded = value.round();
    if rounded < f64::from(i32::MIN) || rounded > f64::from(i32::MAX) {
        return Err(GeometryError::OutOfBounds);
    }
    Ok(rounded as i32)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MonitorMapping {
    pub origin_x: f64,
    pub origin_y: f64,
    pub scale: f64,
}

impl MonitorMapping {
    pub fn new(origin_x: f64, origin_y: f64, scale: f64) -> Result<Self, GeometryError> {
        if !origin_x.is_finite() || !origin_y.is_finite() || !scale.is_finite() || scale <= 0.0 {
            return Err(GeometryError::InvalidDimensions);
        }
        Ok(Self {
            origin_x,
            origin_y,
            scale,
        })
    }

    pub fn local_to_root(&self, point: Point) -> Result<Point, GeometryError> {
        if !point.x.is_finite() || !point.y.is_finite() {
            return Err(GeometryError::NonFinite);
        }
        Ok(Point {
            x: self.origin_x + point.x * self.scale,
            y: self.origin_y + point.y * self.scale,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanvasTransform {
    pub scale: f64,
    pub offset_x: f64,
    pub offset_y: f64,
}

impl CanvasTransform {
    pub fn fit(
        image_width: f64,
        image_height: f64,
        widget_width: f64,
        widget_height: f64,
    ) -> Result<Self, GeometryError> {
        if !image_width.is_finite()
            || !image_height.is_finite()
            || !widget_width.is_finite()
            || !widget_height.is_finite()
            || image_width <= 0.0
            || image_height <= 0.0
            || widget_width <= 0.0
            || widget_height <= 0.0
        {
            return Err(GeometryError::InvalidDimensions);
        }
        let scale = (widget_width / image_width)
            .min(widget_height / image_height)
            .min(1.0);
        let offset_x = (widget_width - image_width * scale) / 2.0;
        let offset_y = (widget_height - image_height * scale) / 2.0;
        Ok(Self {
            scale,
            offset_x,
            offset_y,
        })
    }

    pub fn widget_to_image(&self, point: Point) -> Result<Point, GeometryError> {
        self.validate(point)?;
        Ok(Point {
            x: (point.x - self.offset_x) / self.scale,
            y: (point.y - self.offset_y) / self.scale,
        })
    }

    pub fn image_to_widget(&self, point: Point) -> Result<Point, GeometryError> {
        self.validate(point)?;
        Ok(Point {
            x: point.x * self.scale + self.offset_x,
            y: point.y * self.scale + self.offset_y,
        })
    }

    fn validate(&self, point: Point) -> Result<(), GeometryError> {
        if !self.scale.is_finite()
            || !self.offset_x.is_finite()
            || !self.offset_y.is_finite()
            || self.scale <= 0.0
        {
            return Err(GeometryError::InvalidDimensions);
        }
        if !point.x.is_finite() || !point.y.is_finite() {
            return Err(GeometryError::NonFinite);
        }
        Ok(())
    }
}
