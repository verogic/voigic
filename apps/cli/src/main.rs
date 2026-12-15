//! The voigic command line. `speak` turns text into a WAV file with a voice recipe, `narrate`
//! turns a script into a narration with captions, `doctor`
//! reports what is missing and runs the device check, and `install` fetches the pinned runtimes.

mod features;

use std::process::ExitCode;

const USAGE: &str = "\
  voigic speak --recipe <file> [--out <file.wav>] [--model <folder>] [--onnxruntime <file>]
               [--espeak-ng <program>] [--json] <text | ->
  voigic speak --recipe <file> --jobs <file | ->      a JSON list of { text, file, speed }, one model load
  voigic narrate --recipe <file> --script <file.txt|file.md> [--out <folder/name>]
                 [--pronunciations <file>] [--mp3] [--ffmpeg <program>] [--json]
  voigic doctor [--speak] [--json] [--model <folder>] [--onnxruntime <file>] [--espeak-ng <program>]
  voigic install <kokoro | onnxruntime | espeak-ng | all>... [--yes] [--from <folder>] [--plan] [--json]
  voigic --version";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.first().map(String::as_str) {
        Some("speak") => features::speak::run(&arguments[1..]),
        Some("narrate") => features::narrate::run(&arguments[1..]),
        Some("doctor") => features::doctor::run(&arguments[1..]),
        Some("install") => features::install::run(&arguments[1..]),
        Some("--version") => {
            println!("voigic {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("usage:\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
