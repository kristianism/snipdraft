use snipdraft::cli::{Command, parse_args};
use snipdraft::error::AppError;

#[test]
fn no_arguments_open_application_window() {
    assert_eq!(parse_args(["snipdraft"]).unwrap(), Command::Application);
}

#[test]
fn capture_region_selects_region_mode() {
    assert_eq!(
        parse_args(["snipdraft", "capture", "--region"]).unwrap(),
        Command::CaptureRegion
    );
}

#[test]
fn version_selects_version_mode() {
    assert_eq!(
        parse_args(["snipdraft", "--version"]).unwrap(),
        Command::Version
    );
}

#[test]
fn unknown_argument_is_usage_error() {
    let error = parse_args(["snipdraft", "--bogus"]).unwrap_err();
    assert_eq!(error.exit_code(), 1);
    assert!(error.shows_error());
}

#[test]
fn cancel_is_not_an_error_dialog() {
    let error = AppError::Cancelled;
    assert_eq!(error.exit_code(), 2);
    assert!(!error.shows_error());
}
