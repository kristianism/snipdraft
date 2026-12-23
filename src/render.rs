use crate::model::geometry::IntRect;

pub fn crop_surface(
    src: &cairo::ImageSurface,
    rect: IntRect,
) -> anyhow::Result<cairo::ImageSurface> {
    rect.ensure_inside(src.width(), src.height())?;
    src.flush();
    let out = cairo::ImageSurface::create(cairo::Format::ARgb32, rect.width, rect.height)?;
    {
        let cr = cairo::Context::new(&out)?;
        cr.set_source_surface(src, -f64::from(rect.x), -f64::from(rect.y))?;
        cr.paint()?;
    }
    out.flush();
    Ok(out)
}
