use snipdraft::cli::{Command, parse_args};

fn main() {
    let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    let code = match parse_args(args) {
        Ok(Command::Version) => {
            println!("snipdraft {}", env!("CARGO_PKG_VERSION"));
            0
        }
        Ok(Command::Help(text)) => {
            print!("{text}");
            0
        }
        Ok(Command::Application) => snipdraft::app::run_gtk(),
        Ok(Command::CaptureRegion) => snipdraft::app::run_capture(),
        Err(error) => {
            if error.shows_error() {
                eprintln!("{error}");
            }
            error.exit_code()
        }
    };
    std::process::exit(code);
}
