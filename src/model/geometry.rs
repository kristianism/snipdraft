use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntRect {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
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
        x.checked_add(width).ok_or(GeometryError::OutOfBounds)?;
        y.checked_add(height).ok_or(GeometryError::OutOfBounds)?;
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
        let width = i32::try_from(width).map_err(|_| GeometryError::OutOfBounds)?;
        let height = i32::try_from(height).map_err(|_| GeometryError::OutOfBounds)?;
        Self::new(x, y, width, height)
    }

    pub fn x(&self) -> i32 {
        self.x
    }

    pub fn y(&self) -> i32 {
        self.y
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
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
        let x = i32::try_from(x1).map_err(|_| GeometryError::OutOfBounds)?;
        let y = i32::try_from(y1).map_err(|_| GeometryError::OutOfBounds)?;
        let width = i32::try_from(x2 - x1).map_err(|_| GeometryError::OutOfBounds)?;
        let height = i32::try_from(y2 - y1).map_err(|_| GeometryError::OutOfBounds)?;
        Self::new(x, y, width, height)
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
    if !value.is_finite() {
        return Err(GeometryError::NonFinite);
    }
    let rounded = value.round();
    if rounded < f64::from(i32::MIN) || rounded > f64::from(i32::MAX) {
        return Err(GeometryError::OutOfBounds);
    }
    Ok(rounded as i32)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MonitorMapping {
    origin_x: f64,
    origin_y: f64,
    scale: f64,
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

    pub fn origin_x(&self) -> f64 {
        self.origin_x
    }

    pub fn origin_y(&self) -> f64 {
        self.origin_y
    }

    pub fn scale(&self) -> f64 {
        self.scale
    }

    pub fn local_to_root(&self, point: Point) -> Result<Point, GeometryError> {
        if !point.x.is_finite() || !point.y.is_finite() {
            return Err(GeometryError::NonFinite);
        }
        let x = self.origin_x + point.x * self.scale;
        let y = self.origin_y + point.y * self.scale;
        if !x.is_finite() || !y.is_finite() {
            return Err(GeometryError::NonFinite);
        }
        Ok(Point { x, y })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanvasTransform {
    scale: f64,
    offset_x: f64,
    offset_y: f64,
}

impl CanvasTransform {
    pub fn new(scale: f64, offset_x: f64, offset_y: f64) -> Result<Self, GeometryError> {
        if !scale.is_finite() || !offset_x.is_finite() || !offset_y.is_finite() || scale <= 0.0 {
            return Err(GeometryError::InvalidDimensions);
        }
        Ok(Self {
            scale,
            offset_x,
            offset_y,
        })
    }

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
        Self::new(scale, offset_x, offset_y)
    }

    pub fn scale(&self) -> f64 {
        self.scale
    }

    pub fn offset_x(&self) -> f64 {
        self.offset_x
    }

    pub fn offset_y(&self) -> f64 {
        self.offset_y
    }

    pub fn widget_to_image(&self, point: Point) -> Result<Point, GeometryError> {
        self.validate_point(point)?;
        let x = (point.x - self.offset_x) / self.scale;
        let y = (point.y - self.offset_y) / self.scale;
        if !x.is_finite() || !y.is_finite() {
            return Err(GeometryError::NonFinite);
        }
        Ok(Point { x, y })
    }

    pub fn image_to_widget(&self, point: Point) -> Result<Point, GeometryError> {
        self.validate_point(point)?;
        let x = point.x * self.scale + self.offset_x;
        let y = point.y * self.scale + self.offset_y;
        if !x.is_finite() || !y.is_finite() {
            return Err(GeometryError::NonFinite);
        }
        Ok(Point { x, y })
    }

    fn validate_point(&self, point: Point) -> Result<(), GeometryError> {
        if !point.x.is_finite() || !point.y.is_finite() {
            return Err(GeometryError::NonFinite);
        }
        Ok(())
    }
}
