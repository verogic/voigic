use std::io::Read;
use std::process::ExitCode;

use voigic_core::features::doctor::{locate_runtimes, RuntimeOverrides};
use voigic_core::features::export::write_wav;
use voigic_core::features::runtime_install::home_folder;
use voigic_core::features::speak::{Speaker, Speech};
use voigic_core::features::voice_recipe::read_voice_recipe;

use super::parse_speak_arguments_algorithm::parse_speak_arguments;
use super::speak_arguments_contract::SpeakArguments;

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
    let overrides = RuntimeOverrides {
        model_folder: parsed.model.clone(),
        onnx_runtime: parsed.onnx_runtime.clone(),
        espeak_ng: parsed.espeak_ng.clone(),
    };
    let files = locate_runtimes(home_folder().as_deref(), &overrides)
        .speaker_files()
        .map_err(|e| e.to_string())?;
    let mut speaker = Speaker::open(files).map_err(|e| e.to_string())?;
    let speech = speaker.speak(&text, &recipe).map_err(|e| e.to_string())?;
    write_wav(&parsed.out, &speech.samples, speech.sample_rate)
        .map_err(|e| format!("cannot write {}: {e}", parsed.out.display()))?;
    Ok(speech)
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
