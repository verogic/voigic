use std::path::{Path, PathBuf};

use crate::features::narration::Narration;
use crate::integrations::ffmpeg::{Ffmpeg, FfmpegError};

use super::captions_mapper::{srt, timing_json, transcript, webvtt};
use super::write_wav_use_case::write_wav;

/// Writes a narration's files beside each other: `<name>.wav`, `.vtt`, `.srt`, `.txt` and
/// `.timing.json`, and `<name>.mp3` when FFmpeg is given.
///
/// # Parameters
///
/// - `folder`: the folder. It is made when it does not exist.
/// - `name`: the file name without an extension.
/// - `narration`: the narration.
/// - `ffmpeg`: FFmpeg, to write the MP3 as well.
///
/// # Returns
///
/// The files written, in order.
///
/// # Errors
///
/// Returns a message when a file cannot be written or FFmpeg fails. The files written before
/// the failure stay.
pub fn write_narration(
    folder: &Path,
    name: &str,
    narration: &Narration,
    ffmpeg: Option<&Ffmpeg>,
) -> Result<Vec<PathBuf>, String> {
    std::fs::create_dir_all(folder)
        .map_err(|e| format!("cannot make {}: {e}", folder.display()))?;
    let path = |extension: &str| folder.join(format!("{name}.{extension}"));
    let mut written = Vec::new();
    let wav = path("wav");
    write_wav(&wav, &narration.samples, narration.sample_rate)
        .map_err(|e| format!("cannot write {}: {e}", wav.display()))?;
    written.push(wav.clone());
    let timing = serde_json::to_string_pretty(&timing_json(narration)).unwrap_or_default() + "\n";
    for (extension, text) in [
        ("vtt", webvtt(narration)),
        ("srt", srt(narration)),
        ("txt", transcript(narration)),
        ("timing.json", timing),
    ] {
        let file = path(extension);
        std::fs::write(&file, text).map_err(|e| format!("cannot write {}: {e}", file.display()))?;
        written.push(file);
    }
    if let Some(ffmpeg) = ffmpeg {
        let mp3 = path("mp3");
        ffmpeg
            .encode_mp3(&wav, &mp3)
            .map_err(|e: FfmpegError| e.to_string())?;
        written.push(mp3);
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::narration::{BlockTiming, SentenceTiming};

    #[test]
    fn writes_the_five_files_without_ffmpeg() {
        let folder = std::env::temp_dir().join(format!("voigic-export-{}", std::process::id()));
        let narration = Narration {
            samples: vec![0.1; 2400],
            sample_rate: 24_000,
            blocks: vec![BlockTiming {
                text: "Hi.".to_owned(),
                start: 0,
                end: 2400,
                sentences: vec![SentenceTiming {
                    text: "Hi.".to_owned(),
                    start: 0,
                    end: 2400,
                }],
            }],
        };
        let files = write_narration(&folder, "intro", &narration, None).unwrap();
        let names: Vec<String> = files
            .iter()
            .map(|file| file.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            names,
            [
                "intro.wav",
                "intro.vtt",
                "intro.srt",
                "intro.txt",
                "intro.timing.json"
            ]
        );
        assert!(std::fs::read_to_string(folder.join("intro.vtt"))
            .unwrap()
            .contains("00:00:00.100\nHi."));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
