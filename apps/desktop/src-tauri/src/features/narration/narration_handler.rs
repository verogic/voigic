use std::path::Path;
use std::sync::atomic::Ordering;

use serde_json::{json, Value};
use tauri::ipc::Response;
use tauri::{AppHandle, Emitter, Manager};
use voigic_core::features::export::{wav_bytes, write_narration};
use voigic_core::features::narration::{
    assemble_narration, narrate_block, narrate_block_from_takes, parse_script, speak_parler_takes,
    Block, Narration, ParlerTakes, PronunciationList, ScriptKind, PRONUNCIATIONS_FORMAT,
};
use voigic_core::features::speak::SAMPLE_RATE;
use voigic_core::features::voice_recipe::{validate_voice_recipe, VoiceRecipe, PARLER_ENGINE_ID};
use voigic_core::integrations::ffmpeg::Ffmpeg;

use super::narration_store::NarrationStore;
use crate::features::engine::Engine;

/// The command that installs FFmpeg on Windows, for the window to show.
const FFMPEG_COMMAND: &str = "winget install --id Gyan.FFmpeg -e";

/// The largest script or list file that the window reads, in bytes.
const MAX_TEXT_FILE: u64 = 2 * 1024 * 1024;

/// Speaks a script block by block. Blocks already spoken with the same recipe and
/// pronunciation list come from the cache. Emits `narration-progress` with `{ block, blocks }`
/// before each block.
///
/// # Parameters
///
/// - `recipe`: the voice recipe.
/// - `script`: the script text.
/// - `markdown`: true when the script is Markdown.
/// - `pronunciations`: the pronunciation list.
///
/// # Returns
///
/// `{ seconds, spoken, blocks: [{ index, text, start, end, sentences }] }`, with times in
/// seconds. `spoken` counts the blocks that were not in the cache.
///
/// # Errors
///
/// Returns a message when the recipe is not valid, the script is empty, a sentence fails, or
/// the user stopped it.
#[tauri::command]
pub async fn narrate_script(
    app: AppHandle,
    recipe: VoiceRecipe,
    script: String,
    markdown: bool,
    pronunciations: PronunciationList,
) -> Result<Value, String> {
    validate_voice_recipe(&recipe).map_err(|error| error.to_string())?;
    let kind = if markdown {
        ScriptKind::Markdown
    } else {
        ScriptKind::Text
    };
    let parsed = parse_script(&script, kind);
    if parsed.blocks.is_empty() {
        return Err("the script holds no text to say".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<NarrationStore>();
        store.stop.store(false, Ordering::SeqCst);
        let shared = format!(
            "{}\n{}",
            serde_json::to_string(&recipe).unwrap_or_default(),
            serde_json::to_string(&pronunciations).unwrap_or_default()
        );
        let count = parsed.blocks.len();
        // Parler-TTS makes every new sentence first, in batches across blocks.
        let takes = if recipe.engine.id == PARLER_ENGINE_ID {
            let new: Vec<&Block> = parsed
                .blocks
                .iter()
                .filter(|block| store.cached(&format!("{shared}\n{block:?}")).is_none())
                .collect();
            let progress_app = app.clone();
            app.state::<Engine>().with_parler(|speaker| {
                speak_parler_takes(speaker, &recipe, &new, &pronunciations, &mut |done, all| {
                    let _ = progress_app.emit(
                        "narration-progress",
                        json!({ "sentence": done, "sentences": all }),
                    );
                })
                .map_err(|error| error.to_string())
            })?
        } else {
            ParlerTakes::default()
        };
        let mut blocks = Vec::with_capacity(count);
        let mut spoken = 0;
        for (index, block) in parsed.blocks.iter().enumerate() {
            if store.stop.load(Ordering::SeqCst) {
                return Err("the narration was stopped".to_string());
            }
            let _ = app.emit(
                "narration-progress",
                json!({ "block": index + 1, "blocks": count }),
            );
            let key = format!("{shared}\n{block:?}");
            let audio = match store.cached(&key) {
                Some(audio) => audio,
                None => {
                    let audio = if recipe.engine.id == PARLER_ENGINE_ID {
                        narrate_block_from_takes(&takes, &recipe, block, &pronunciations, index + 1)
                            .map_err(|error| error.to_string())?
                    } else {
                        app.state::<Engine>().with_speaker(|speaker| {
                            narrate_block(speaker, &recipe, block, &pronunciations, index + 1)
                                .map_err(|error| error.to_string())
                        })?
                    };
                    store.keep(key, audio.clone());
                    spoken += 1;
                    audio
                }
            };
            blocks.push(audio);
        }
        let narration = assemble_narration(&blocks, SAMPLE_RATE);
        let summary = describe(&narration, spoken);
        store.set_last(narration);
        Ok(summary)
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Stops the narration that runs, after its current block.
#[tauri::command]
pub fn stop_narration(app: AppHandle) {
    app.state::<NarrationStore>()
        .stop
        .store(true, Ordering::SeqCst);
}

/// The audio of the last narration, whole or one block.
///
/// # Parameters
///
/// - `block`: the block number from 1, or `None` for the whole narration.
///
/// # Returns
///
/// A 16-bit PCM WAV file, as raw bytes.
///
/// # Errors
///
/// Returns a message when there is no narration or no such block.
#[tauri::command]
pub fn narration_audio(app: AppHandle, block: Option<usize>) -> Result<Response, String> {
    app.state::<NarrationStore>().with_last(|narration| {
        let samples = match block {
            None => &narration.samples[..],
            Some(number) => {
                let timing = number
                    .checked_sub(1)
                    .and_then(|index| narration.blocks.get(index))
                    .ok_or(format!("there is no block {number}"))?;
                &narration.samples[timing.start..timing.end]
            }
        };
        Ok(Response::new(wav_bytes(samples, narration.sample_rate)))
    })
}

/// Writes the last narration's files: WAV, WebVTT, SRT, transcript, timing JSON, and MP3 when
/// asked.
///
/// # Parameters
///
/// - `folder`: the folder, which the user picked.
/// - `name`: the file name without an extension.
/// - `mp3`: true to write the MP3 as well, with FFmpeg.
///
/// # Returns
///
/// The paths written.
///
/// # Errors
///
/// Returns a message when the name is not a plain file name, there is no narration, FFmpeg is
/// missing, or a file cannot be written.
#[tauri::command]
pub async fn export_narration(
    app: AppHandle,
    folder: String,
    name: String,
    mp3: bool,
) -> Result<Vec<String>, String> {
    let name = name.trim().to_owned();
    if name.is_empty() || name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) {
        return Err("the name must be a plain file name".into());
    }
    let ffmpeg = mp3
        .then(|| Ffmpeg::find(None))
        .transpose()
        .map_err(|error| error.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<NarrationStore>().with_last(|narration| {
            write_narration(Path::new(&folder), &name, narration, ffmpeg.as_ref()).map(|files| {
                files
                    .iter()
                    .map(|file| file.display().to_string())
                    .collect()
            })
        })
    })
    .await
    .map_err(|error| error.to_string())?
}

/// What the narration export can use on this computer.
///
/// # Returns
///
/// `{ ffmpeg, ffmpegCommand }`: the FFmpeg program or `null`, and the command that installs it.
#[tauri::command]
pub fn narration_tools() -> Value {
    json!({
        "ffmpeg": Ffmpeg::find(None).ok().map(|ffmpeg| ffmpeg.program().display().to_string()),
        "ffmpegCommand": FFMPEG_COMMAND,
    })
}

/// Reads a script or a pronunciation list that the user picked or dropped.
///
/// # Parameters
///
/// - `path`: a `.txt`, `.md` or `.json` file, at most 2 MiB.
///
/// # Returns
///
/// The text.
///
/// # Errors
///
/// Returns a message for another kind of file, a larger file, or a file that cannot be read.
#[tauri::command]
pub fn read_text_file(path: String) -> Result<String, String> {
    let file = Path::new(&path);
    let allowed = file
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            ["txt", "md", "json"]
                .iter()
                .any(|allowed| extension.eq_ignore_ascii_case(allowed))
        });
    if !allowed {
        return Err("voigic opens .txt, .md and .json files only".into());
    }
    let size = std::fs::metadata(file)
        .map_err(|error| format!("cannot read {path}: {error}"))?
        .len();
    if size > MAX_TEXT_FILE {
        return Err(format!("{path} is larger than 2 MiB"));
    }
    std::fs::read_to_string(file).map_err(|error| format!("cannot read {path}: {error}"))
}

/// Checks and writes a pronunciation list file, as indented JSON.
///
/// # Parameters
///
/// - `path`: the file, which the user picked in the save dialog.
/// - `list`: the list.
///
/// # Errors
///
/// Returns a message when the list is not valid or the file cannot be written.
#[tauri::command]
pub fn write_pronunciations_file(path: String, list: PronunciationList) -> Result<(), String> {
    let text = serde_json::to_string_pretty(&list).map_err(|error| error.to_string())?;
    PronunciationList::from_json(&text)?;
    if list.format != PRONUNCIATIONS_FORMAT {
        return Err(format!("the format must be {PRONUNCIATIONS_FORMAT}"));
    }
    std::fs::write(&path, format!("{text}\n"))
        .map_err(|error| format!("cannot write {path}: {error}"))
}

/// The summary of a narration for the window, with times in seconds.
fn describe(narration: &Narration, spoken: usize) -> Value {
    let rate = f64::from(narration.sample_rate);
    let seconds = |sample: usize| (sample as f64 / rate * 1000.0).round() / 1000.0;
    json!({
        "seconds": seconds(narration.samples.len()),
        "spoken": spoken,
        "blocks": narration.blocks.iter().enumerate().map(|(index, block)| json!({
            "index": index + 1,
            "text": block.text,
            "start": seconds(block.start),
            "end": seconds(block.end),
            "sentences": block.sentences.len(),
        })).collect::<Vec<_>>(),
    })
}
