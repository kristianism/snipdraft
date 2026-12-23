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
        Ok(Command::CaptureRegion) => {
            eprintln!("capture backend unavailable: region capture is not implemented yet");
            3
        }
        Err(error) => {
            if error.shows_error() {
                eprintln!("{error}");
            }
            error.exit_code()
        }
    };
    std::process::exit(code);
}
