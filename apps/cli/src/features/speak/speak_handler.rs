use std::io::Read;
use std::process::ExitCode;

use voigic_core::features::doctor::{locate_runtimes, RuntimeOverrides};
use voigic_core::features::export::write_wav;
use voigic_core::features::parler_speech::{locate_parler, ParlerSpeaker};
use voigic_core::features::runtime_install::home_folder;
use voigic_core::features::speak::{Speaker, Speech};
use voigic_core::features::voice_recipe::{read_voice_recipe, VoiceRecipe, PARLER_ENGINE_ID};

use super::parse_speak_arguments_algorithm::parse_speak_arguments;
use super::speak_arguments_contract::SpeakArguments;
use super::speak_jobs_mapper::speak_jobs;

/// Runs `voigic speak`: reads the recipe, speaks the text (or each job of `--jobs`) and writes
/// the WAV file.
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
    if parsed.jobs.is_some() {
        return match speak_batch(&parsed) {
            Ok(count) => {
                if parsed.json {
                    println!("{}", serde_json::json!({ "ok": true, "files": count }));
                } else {
                    println!("wrote {count} files");
                }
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
        };
    }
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

/// Opens the speaker with the runtimes the arguments name or voigic finds.
fn open_speaker(parsed: &SpeakArguments) -> Result<Speaker, String> {
    let overrides = RuntimeOverrides {
        model_folder: parsed.model.clone(),
        onnx_runtime: parsed.onnx_runtime.clone(),
        espeak_ng: parsed.espeak_ng.clone(),
    };
    let files = locate_runtimes(home_folder().as_deref(), &overrides)
        .speaker_files()
        .map_err(|e| e.to_string())?;
    Speaker::open(files).map_err(|e| e.to_string())
}

/// Speaks sentences with Parler-TTS, in batches, with one loaded model. `--model` names the
/// model folder and `--onnx-runtime` the ONNX Runtime library, when given.
fn speak_parler(
    parsed: &SpeakArguments,
    items: &[(String, VoiceRecipe)],
) -> Result<Vec<Speech>, String> {
    let files = locate_parler(
        home_folder().as_deref(),
        parsed.model.as_deref(),
        parsed.onnx_runtime.as_deref(),
    )
    .map_err(|e| e.to_string())?;
    let mut speaker = ParlerSpeaker::open(&files).map_err(|e| e.to_string())?;
    if !parsed.json {
        eprintln!("Parler-TTS runs on the {:?}", speaker.device());
    }
    speaker
        .speak_recipes(items, &mut |_| {})
        .map_err(|e| e.to_string())
}

/// Speaks a `--jobs` batch with one loaded model: each job's text into its WAV file, with its
/// speed in place of the recipe's when given.
fn speak_batch(parsed: &SpeakArguments) -> Result<usize, String> {
    let recipe = read_voice_recipe(&parsed.recipe).map_err(|e| e.to_string())?;
    let json = match parsed.jobs.as_deref() {
        Some("-") | None => {
            let mut json = String::new();
            std::io::stdin()
                .read_to_string(&mut json)
                .map_err(|e| format!("cannot read the jobs: {e}"))?;
            json
        }
        Some(path) => {
            std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?
        }
    };
    let jobs = speak_jobs(&json)?;
    if recipe.engine.id == PARLER_ENGINE_ID {
        let items: Vec<(String, VoiceRecipe)> = jobs
            .iter()
            .map(|job| {
                let mut recipe = recipe.clone();
                if let Some(speed) = job.speed {
                    recipe.speed = speed;
                }
                (job.text.clone(), recipe)
            })
            .collect();
        for (job, speech) in jobs.iter().zip(speak_parler(parsed, &items)?) {
            write_wav(&job.file, &speech.samples, speech.sample_rate)
                .map_err(|e| format!("cannot write {}: {e}", job.file.display()))?;
        }
        return Ok(jobs.len());
    }
    let mut speaker = open_speaker(parsed)?;
    for job in &jobs {
        let mut recipe = recipe.clone();
        if let Some(speed) = job.speed {
            recipe.speed = speed;
        }
        let speech = speaker
            .speak(&job.text, &recipe)
            .map_err(|e| format!("{}: {e}", job.file.display()))?;
        write_wav(&job.file, &speech.samples, speech.sample_rate)
            .map_err(|e| format!("cannot write {}: {e}", job.file.display()))?;
    }
    Ok(jobs.len())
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
    let speech = if recipe.engine.id == PARLER_ENGINE_ID {
        speak_parler(parsed, &[(text, recipe)])?.remove(0)
    } else {
        let mut speaker = open_speaker(parsed)?;
        speaker.speak(&text, &recipe).map_err(|e| e.to_string())?
    };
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
