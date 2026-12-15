use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;

use voigic_core::features::export::write_wav;
use voigic_core::features::speak::{Speaker, SpeakerFiles, Speech};
use voigic_core::features::voice_recipe::read_voice_recipe;
use voigic_core::integrations::espeak_ng::EspeakNg;
use voigic_core::integrations::onnx_runtime::find_onnx_runtime;

use super::parse_speak_arguments_algorithm::parse_speak_arguments;
use super::speak_arguments_contract::SpeakArguments;

/// The environment variable that names the model folder.
const MODEL_DIR_ENV: &str = "VOIGIC_MODEL_DIR";

/// Runs `voigic speak`: reads the recipe, speaks the text and writes the WAV file.
///
/// # Parameters
///
/// - `arguments`: the arguments after `speak`.
///
/// # Returns
///
/// 0 when the file is written, 1 when speaking fails, 2 when the arguments are wrong.
pub fn run(arguments: &[String]) -> ExitCode {
    let parsed = match parse_speak_arguments(arguments) {
        Ok(parsed) => parsed,
        Err(message) => {
            eprintln!("voigic speak: {message}");
            return ExitCode::from(2);
        }
    };
    match speak(&parsed) {
        Ok(speech) => {
            report_success(&parsed, &speech);
            ExitCode::SUCCESS
        }
        Err(message) => {
            if parsed.json {
                println!("{}", serde_json::json!({ "ok": false, "message": message }));
            } else {
                eprintln!("voigic speak: {message}");
            }
            ExitCode::FAILURE
        }
    }
}

fn speak(parsed: &SpeakArguments) -> Result<Speech, String> {
    let recipe = read_voice_recipe(&parsed.recipe).map_err(|e| e.to_string())?;
    let text = if parsed.text == "-" {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|e| format!("cannot read the text: {e}"))?;
        text
    } else {
        parsed.text.clone()
    };
    let model = model_folder(parsed)?;
    let files = SpeakerFiles {
        model: model.join("kokoro-v1.0.onnx"),
        voices: model.join("voices-v1.0.bin"),
        onnx_runtime: find_onnx_runtime(parsed.onnx_runtime.as_deref())
            .map_err(|e| e.to_string())?,
        espeak: EspeakNg::find(parsed.espeak_ng.as_deref()).map_err(|e| e.to_string())?,
    };
    let mut speaker = Speaker::open(files).map_err(|e| e.to_string())?;
    let speech = speaker.speak(&text, &recipe).map_err(|e| e.to_string())?;
    write_wav(&parsed.out, &speech.samples, speech.sample_rate)
        .map_err(|e| format!("cannot write {}: {e}", parsed.out.display()))?;
    Ok(speech)
}

/// The model folder: `--model`, then the environment variable, then the folder that
/// `voigic install` will use (milestone 2).
fn model_folder(parsed: &SpeakArguments) -> Result<PathBuf, String> {
    let folder = parsed
        .model
        .clone()
        .or_else(|| std::env::var_os(MODEL_DIR_ENV).map(PathBuf::from))
        .or_else(|| std::env::home_dir().map(|home| home.join(".voigic/runtimes/kokoro/1.0")))
        .ok_or("no model folder: name it with --model or VOIGIC_MODEL_DIR")?;
    if folder.join("kokoro-v1.0.onnx").is_file() {
        Ok(folder)
    } else {
        Err(format!(
            "the model folder {} has no kokoro-v1.0.onnx: name it with --model or {MODEL_DIR_ENV}",
            folder.display()
        ))
    }
}

fn report_success(parsed: &SpeakArguments, speech: &Speech) {
    let seconds = speech.samples.len() as f64 / f64::from(speech.sample_rate);
    if parsed.json {
        println!(
            "{}",
            serde_json::json!({
                "ok": true,
                "file": parsed.out.display().to_string(),
                "seconds": seconds,
                "sampleRate": speech.sample_rate,
                "samples": speech.samples.len(),
                "phonemes": speech.phonemes,
            })
        );
    } else {
        println!("wrote {} ({seconds:.2} s)", parsed.out.display());
    }
}
