//! Display-session backend detection for X11 and Wayland portal capture.

use thiserror::Error;

/// Capture backend selected for the current desktop session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionBackend {
    /// Direct X11 root-window capture with the custom selection overlay.
    X11,
    /// Interactive XDG desktop portal screenshot request.
    Portal,
}

/// Failure while detecting the available graphical session backend.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SessionError {
    /// No X11 or Wayland display variable was present.
    #[error("no graphical display is available")]
    NoDisplay,
    /// `SNIPDRAFT_BACKEND` contained a value other than `x11` or `portal`.
    #[error("invalid SNIPDRAFT_BACKEND value: {0}")]
    InvalidOverride(String),
}

/// Read-only environment lookup used by session detection.
pub trait Environment {
    /// Returns a variable value, or `None` when it is unset or non-Unicode.
    fn var(&self, key: &str) -> Option<String>;
}

pub(crate) struct SystemEnvironment;

impl Environment for SystemEnvironment {
    fn var(&self, key: &str) -> Option<String> {
        std::env::var(key).ok()
    }
}

/// Detects whether capture should use X11 or the desktop portal.
///
/// `SNIPDRAFT_BACKEND` overrides automatic detection when set to `x11` or
/// `portal`.
///
/// # Errors
///
/// Returns [`SessionError::InvalidOverride`] for an unknown override or
/// [`SessionError::NoDisplay`] when no graphical display is available.
pub fn detect_session(env: &dyn Environment) -> Result<SessionBackend, SessionError> {
    if let Some(value) = env.var("SNIPDRAFT_BACKEND") {
        return match value.trim().to_ascii_lowercase().as_str() {
            "x11" => Ok(SessionBackend::X11),
            "portal" => Ok(SessionBackend::Portal),
            _ => Err(SessionError::InvalidOverride(value)),
        };
    }

    let session_type = env
        .var("XDG_SESSION_TYPE")
        .unwrap_or_default()
        .to_ascii_lowercase();
    if session_type == "wayland" {
        return Ok(SessionBackend::Portal);
    }
    if session_type == "x11" {
        return if env.var("DISPLAY").is_some() {
            Ok(SessionBackend::X11)
        } else {
            Err(SessionError::NoDisplay)
        };
    }
    if env.var("WAYLAND_DISPLAY").is_some() {
        return Ok(SessionBackend::Portal);
    }
    if env.var("DISPLAY").is_some() {
        return Ok(SessionBackend::X11);
    }
    Err(SessionError::NoDisplay)
}
