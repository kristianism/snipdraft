use clap::{Parser, Subcommand, error::ErrorKind};

use crate::error::AppError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Application,
    CaptureRegion,
    Version,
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
