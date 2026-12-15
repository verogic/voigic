//! Golden tests: voigic must give the samples of kokoro-onnx 0.6.1 for the same recipe.
//!
//! The references in `tests/golden` come from `tools/golden/make_reference.py`. The tests need
//! the Kokoro model, so they are ignored by default. Run them with:
//!
//! ```text
//! VOIGIC_MODEL_DIR=<folder with kokoro-v1.0.onnx and voices-v1.0.bin> ORT_DYLIB_PATH=<onnxruntime library>
//!   cargo test -p voigic-core --test golden_speech_test -- --ignored
//! ```
//!
//! The phoneme test also needs espeak-ng (on the PATH or in `VOIGIC_ESPEAK_NG`).

use std::path::{Path, PathBuf};

use voigic_core::features::speak::{phonemize, Speaker, SpeakerFiles};
use voigic_core::features::voice_blend::blend_recipe;
use voigic_core::features::voice_recipe::{parse_voice_recipe, VoiceRecipe};
use voigic_core::integrations::espeak_ng::EspeakNg;
use voigic_core::integrations::onnx_runtime::find_onnx_runtime;

/// The largest difference between two samples that counts as the same sound.
const TOLERANCE: f32 = 1e-4;

struct Case {
    name: String,
    recipe: VoiceRecipe,
    text: String,
    phonemes: String,
    samples: Vec<f32>,
}

fn cases() -> Vec<Case> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    let mut names: Vec<PathBuf> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    names.sort();
    names
        .into_iter()
        .map(|json| {
            let record: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
            let raw = std::fs::read(json.with_extension("f32")).unwrap();
            Case {
                name: json.file_stem().unwrap().to_string_lossy().into_owned(),
                recipe: parse_voice_recipe(&record["recipe"].to_string()).unwrap(),
                text: record["text"].as_str().unwrap().to_owned(),
                phonemes: record["phonemes"].as_str().unwrap().to_owned(),
                samples: raw
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|b| f32::from_le_bytes(*b))
                    .collect(),
            }
        })
        .collect()
}

fn speaker(espeak: EspeakNg) -> Speaker {
    let folder = PathBuf::from(std::env::var_os("VOIGIC_MODEL_DIR").expect("set VOIGIC_MODEL_DIR"));
    Speaker::open(SpeakerFiles {
        model: folder.join("kokoro-v1.0.onnx"),
        voices: folder.join("voices-v1.0.bin"),
        onnx_runtime: find_onnx_runtime(None).expect("set ORT_DYLIB_PATH"),
        espeak,
    })
    .unwrap()
}

#[test]
#[ignore = "needs the Kokoro model: set VOIGIC_MODEL_DIR and ORT_DYLIB_PATH"]
fn samples_match_kokoro_onnx_for_the_same_phonemes() {
    let mut speaker = speaker(EspeakNg::new(PathBuf::from("not-used"), None));
    for case in cases() {
        let voice = blend_recipe(speaker.voices(), &case.recipe).unwrap();
        let speech = speaker
            .speak_phonemes(&case.phonemes, &voice, case.recipe.speed as f32, true)
            .unwrap();
        assert_eq!(
            speech.samples.len(),
            case.samples.len(),
            "{}: sample count",
            case.name
        );
        let worst = speech
            .samples
            .iter()
            .zip(&case.samples)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0_f32, f32::max);
        println!(
            "{}: {} samples, largest difference {worst:e}",
            case.name,
            case.samples.len()
        );
        assert!(
            worst <= TOLERANCE,
            "{}: largest difference {worst}",
            case.name
        );
    }
}

#[test]
#[ignore = "needs espeak-ng: put it on the PATH or set VOIGIC_ESPEAK_NG"]
fn phonemes_match_phonemizer() {
    let espeak = EspeakNg::find(None).unwrap();
    for case in cases() {
        let phonemes = phonemize(&espeak, &case.text, case.recipe.language).unwrap();
        assert_eq!(phonemes, case.phonemes, "{}", case.name);
    }
}
