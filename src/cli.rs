//! Command-line parsing for the application and capture entry points.

use clap::{Parser, Subcommand, error::ErrorKind};

use crate::error::AppError;

/// Parsed user-facing command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Open the idle application window.
    Application,
    /// Start an interactive region capture.
    CaptureRegion,
    /// Print the package version.
    Version,
    /// Print the rendered help text.
    Help(String),
}

#[derive(Debug, Parser)]
#[command(
    name = "snipdraft",
    version,
    about = "Local screenshot capture, annotation, and OCR utility"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<CliSubcommand>,
}

#[derive(Debug, Subcommand)]
enum CliSubcommand {
    Capture {
        #[arg(long)]
        region: bool,
    },
}

/// Parses command-line arguments into a [`Command`].
///
/// # Errors
///
/// Returns [`AppError::Usage`] with clap's diagnostic for an unknown option or
/// invalid subcommand. `--help` and `--version` are returned as commands.
pub fn parse_args<I, T>(args: I) -> Result<Command, AppError>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    match Cli::try_parse_from(args) {
        Ok(cli) => match cli.command {
            None => Ok(Command::Application),
            Some(CliSubcommand::Capture { .. }) => Ok(Command::CaptureRegion),
        },
        Err(error) => match error.kind() {
            ErrorKind::DisplayVersion => Ok(Command::Version),
            ErrorKind::DisplayHelp => Ok(Command::Help(error.to_string())),
            _ => Err(AppError::Usage(error.to_string())),
        },
    }
}
