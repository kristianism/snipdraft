use snipdraft::cli::{Command, parse_args};

fn main() {
    let code = match parse_args(std::env::args_os()) {
        Ok(Command::Version) => {
            println!("snipdraft {}", env!("CARGO_PKG_VERSION"));
            0
        }
        Ok(Command::Help(text)) => {
            print!("{text}");
            0
        }
        Ok(Command::CaptureRegion) => match snipdraft::app::capture_region_with_system_backend() {
            Ok(result) => {
                println!(
                    "captured {}x{}",
                    result.surface.width(),
                    result.surface.height()
                );
                0
            }
            Err(error) => {
                if error.shows_error() {
                    eprintln!("{error}");
                }
                error.exit_code()
            }
        },
        Err(error) => {
            if error.shows_error() {
                eprintln!("{error}");
            }
            error.exit_code()
        }
    };
    std::process::exit(code);
}
