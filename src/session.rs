use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionBackend {
    X11,
    Portal,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SessionError {
    #[error("no graphical display is available")]
    NoDisplay,
    #[error("invalid SNIPDRAFT_BACKEND value: {0}")]
    InvalidOverride(String),
}

pub trait Environment {
    fn var(&self, key: &str) -> Option<String>;
}

pub struct SystemEnvironment;

impl Environment for SystemEnvironment {
    fn var(&self, key: &str) -> Option<String> {
        std::env::var(key).ok()
    }
}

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
