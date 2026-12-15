use std::path::Path;
use std::process::ExitCode;

use voigic_core::features::doctor::{locate_runtimes, RuntimeOverrides};
use voigic_core::features::export::write_narration;
use voigic_core::features::narration::{
    narrate_script, narrate_script_parler, parse_script, Narration, PronunciationList, ScriptKind,
};
use voigic_core::features::parler_speech::{locate_parler, ParlerSpeaker};
use voigic_core::features::runtime_install::home_folder;
use voigic_core::features::speak::Speaker;
use voigic_core::features::voice_recipe::{read_voice_recipe, PARLER_ENGINE_ID};
use voigic_core::integrations::ffmpeg::Ffmpeg;

use super::narrate_arguments_contract::NarrateArguments;
use super::parse_narrate_arguments_algorithm::parse_narrate_arguments;

/// Runs `voigic narrate`: reads the recipe, the script and the pronunciation list, speaks the
/// script block by block and writes the WAV, the captions, the transcript and the timing.
///
/// # Parameters
///
/// - `arguments`: the arguments after `narrate`.
///
/// # Returns
///
/// 0 when the files are written, 1 when the narration fails, 2 when the arguments are wrong.
pub fn run(arguments: &[String]) -> ExitCode {
    let parsed = match parse_narrate_arguments(arguments) {
        Ok(parsed) => parsed,
        Err(message) => {
            eprintln!("voigic narrate: {message}");
            return ExitCode::from(2);
        }
    };
    match narrate(&parsed) {
        Ok((narration, files)) => {
            let files: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
            if parsed.json {
                println!(
                    "{}",
                    serde_json::json!({
                        "event": "done",
                        "ok": true,
                        "seconds": narration.seconds(),
                        "blocks": narration.blocks.len(),
                        "files": files,
                    })
                );
            } else {
                println!(
                    "Narrated {} blocks, {:.1} s. Wrote:",
                    narration.blocks.len(),
                    narration.seconds()
                );
                for file in files {
                    println!("  {file}");
                }
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            if parsed.json {
                println!(
                    "{}",
                    serde_json::json!({ "event": "failed", "ok": false, "message": message })
                );
            } else {
                eprintln!("voigic narrate: {message}");
            }
            ExitCode::FAILURE
        }
    }
}

fn narrate(parsed: &NarrateArguments) -> Result<(Narration, Vec<std::path::PathBuf>), String> {
    let recipe = read_voice_recipe(&parsed.recipe).map_err(|e| e.to_string())?;
    let text = std::fs::read_to_string(&parsed.script)
        .map_err(|e| format!("cannot read {}: {e}", parsed.script.display()))?;
    let kind = match parsed.script.extension().and_then(|e| e.to_str()) {
        Some(extension) if extension.eq_ignore_ascii_case("md") => ScriptKind::Markdown,
        _ => ScriptKind::Text,
    };
    let list = match &parsed.pronunciations {
        Some(path) => {
            let json = std::fs::read_to_string(path)
                .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
            PronunciationList::from_json(&json).map_err(|e| format!("{}: {e}", path.display()))?
        }
        None => PronunciationList::default(),
    };
    let ffmpeg = parsed
        .mp3
        .then(|| Ffmpeg::find(parsed.ffmpeg.as_deref()))
        .transpose()
        .map_err(|e| e.to_string())?;
    let script = parse_script(&text, kind);
    let json = parsed.json;
    let narration = if recipe.engine.id == PARLER_ENGINE_ID {
        let files = locate_parler(
            home_folder().as_deref(),
            parsed.model.as_deref(),
            parsed.onnx_runtime.as_deref(),
        )
        .map_err(|e| e.to_string())?;
        let mut speaker = ParlerSpeaker::open(&files).map_err(|e| e.to_string())?;
        narrate_script_parler(&mut speaker, &recipe, &script, &list, &mut |done, count| {
            if json {
                println!(
                    "{}",
                    serde_json::json!({ "event": "sentences", "done": done, "sentences": count })
                );
            } else {
                eprintln!("{done} of {count} sentences");
            }
        })
        .map_err(|e| e.to_string())?
    } else {
        let overrides = RuntimeOverrides {
            model_folder: parsed.model.clone(),
            onnx_runtime: parsed.onnx_runtime.clone(),
            espeak_ng: parsed.espeak_ng.clone(),
        };
        let files = locate_runtimes(home_folder().as_deref(), &overrides)
            .speaker_files()
            .map_err(|e| e.to_string())?;
        let mut speaker = Speaker::open(files).map_err(|e| e.to_string())?;
        narrate_script(
            &mut speaker,
            &recipe,
            &script,
            &list,
            &mut |block, count| {
                if json {
                    println!(
                        "{}",
                        serde_json::json!({ "event": "block", "block": block, "blocks": count })
                    );
                } else {
                    eprintln!("block {block} of {count}");
                }
                true
            },
        )
        .map_err(|e| e.to_string())?
    };
    let folder = parsed
        .out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = parsed
        .out
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or("--out needs a file name")?;
    let files = write_narration(folder, &name, &narration, ffmpeg.as_ref())?;
    Ok((narration, files))
}
