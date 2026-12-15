//! The voigic command line. `speak` turns text into a WAV file with a voice recipe. `doctor`
//! and `install` come in milestone 2.

mod features;

use std::process::ExitCode;

const USAGE: &str = "voigic speak --recipe <file> [--out <file.wav>] [--model <folder>] \
[--onnxruntime <file>] [--espeak-ng <program>] [--json] <text | ->";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.first().map(String::as_str) {
        Some("speak") => features::speak::run(&arguments[1..]),
        Some("--version") => {
            println!("voigic {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("usage: {USAGE}");
            ExitCode::from(2)
        }
    }
}
