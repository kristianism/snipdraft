use snipdraft::session::{Environment, SessionBackend, detect_session};
use std::collections::HashMap;

struct TestEnvironment(HashMap<&'static str, &'static str>);

impl TestEnvironment {
    fn new(pairs: &[(&'static str, &'static str)]) -> Self {
        Self(pairs.iter().copied().collect())
    }
}

impl Environment for TestEnvironment {
    fn var(&self, key: &str) -> Option<String> {
        self.0.get(key).map(|value| (*value).to_string())
    }
}

#[test]
fn wayland_session_with_xwayland_display_still_uses_portal() {
    let env = TestEnvironment::new(&[
        ("XDG_SESSION_TYPE", "wayland"),
        ("WAYLAND_DISPLAY", "wayland-0"),
        ("DISPLAY", ":0"),
    ]);
    assert_eq!(detect_session(&env).unwrap(), SessionBackend::Portal);
}

#[test]
fn plain_x11_session_selects_x11() {
    let env = TestEnvironment::new(&[("XDG_SESSION_TYPE", "x11"), ("DISPLAY", ":0")]);
    assert_eq!(detect_session(&env).unwrap(), SessionBackend::X11);
}

#[test]
fn debug_override_works_and_rejects_unknown_values() {
    let x11 = TestEnvironment::new(&[("SNIPDRAFT_BACKEND", "x11")]);
    assert_eq!(detect_session(&x11).unwrap(), SessionBackend::X11);
    let portal = TestEnvironment::new(&[("SNIPDRAFT_BACKEND", "portal")]);
    assert_eq!(detect_session(&portal).unwrap(), SessionBackend::Portal);
    let invalid = TestEnvironment::new(&[("SNIPDRAFT_BACKEND", "westland")]);
    assert!(detect_session(&invalid).is_err());
}

#[test]
fn missing_display_is_an_error() {
    let env = TestEnvironment::new(&[]);
    assert!(detect_session(&env).is_err());
}
