//! Wayland full-desktop capture source selection.
//!
//! On Cinnamon Wayland (outside Flatpak) Snipdraft uses the Cinnamon
//! compositor's screenshot service, matching the access path Mint's own
//! screenshot tool uses and avoiding a portal permission dialog. On other
//! Wayland desktops and inside Flatpak it falls back to the standard XDG
//! Screenshot portal.

use crate::capture::{CaptureError, cinnamon, portal};
use crate::session::{Environment, SystemEnvironment};

/// Selected full-desktop capture source for a Wayland session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaylandCaptureSource {
    /// Cinnamon compositor D-Bus service (`org.cinnamon.Screenshot`).
    CinnamonCompositor,
    /// Standard XDG Desktop Portal Screenshot interface.
    Portal,
}

/// Selects the Wayland capture source from desktop identity, sandbox state, and
/// Cinnamon service availability.
#[must_use]
pub fn select_capture_source(
    is_cinnamon_desktop: bool,
    is_sandboxed: bool,
    cinnamon_available: bool,
) -> WaylandCaptureSource {
    if is_cinnamon_desktop && !is_sandboxed && cinnamon_available {
        WaylandCaptureSource::CinnamonCompositor
    } else {
        WaylandCaptureSource::Portal
    }
}

fn is_cinnamon_desktop(env: &dyn Environment) -> bool {
    ["XDG_CURRENT_DESKTOP", "XDG_SESSION_DESKTOP"]
        .into_iter()
        .filter_map(|key| env.var(key))
        .any(|value| value.to_ascii_lowercase().contains("cinnamon"))
}

fn is_sandboxed() -> bool {
    std::path::Path::new("/.flatpak-info").exists() || std::env::var_os("FLATPAK_ID").is_some()
}

/// Captures the full desktop for the Wayland selection overlay.
///
/// # Errors
///
/// Returns [`CaptureError::Cancelled`] on portal cancellation, or a capture
/// error when both the Cinnamon path and portal fallback fail.
pub async fn capture_screen() -> Result<cairo::ImageSurface, CaptureError> {
    let cinnamon_desktop = is_cinnamon_desktop(&SystemEnvironment);
    let sandboxed = is_sandboxed();
    let cinnamon_available = cinnamon_desktop && !sandboxed && cinnamon::is_available().await;
    if select_capture_source(cinnamon_desktop, sandboxed, cinnamon_available)
        == WaylandCaptureSource::CinnamonCompositor
        && let Ok(surface) = cinnamon::capture_screen().await
    {
        return Ok(surface);
    }
    portal::capture_screen().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cinnamon_compositor_is_preferred_only_in_unsandboxed_cinnamon() {
        assert_eq!(
            select_capture_source(true, false, true),
            WaylandCaptureSource::CinnamonCompositor
        );
        assert_eq!(
            select_capture_source(true, true, true),
            WaylandCaptureSource::Portal
        );
        assert_eq!(
            select_capture_source(true, false, false),
            WaylandCaptureSource::Portal
        );
        assert_eq!(
            select_capture_source(false, false, true),
            WaylandCaptureSource::Portal
        );
    }
}
