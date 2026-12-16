//! Kokoro and Parler-TTS must load in one process, as in the desktop window. ONNX Runtime
//! allows one environment per process, so both models share it.
//!
//! The test needs Kokoro, Parler-TTS and the DirectML build of ONNX Runtime installed by
//! `voigic install`, so it is ignored by default. Run it with:
//!
//! ```text
//! cargo test -p voigic-core --test kokoro_and_parler_load_test -- --ignored
//! ```

use voigic_core::features::doctor::{locate_runtimes, RuntimeOverrides};
use voigic_core::features::parler_speech::{locate_parler, ParlerSpeaker};
use voigic_core::features::runtime_install::{home_folder, managed_program};
use voigic_core::features::speak::Speaker;

#[test]
#[ignore = "needs Kokoro, Parler-TTS and ONNX Runtime with DirectML installed"]
fn kokoro_then_parler_load_in_one_process() {
    let home = home_folder().expect("a home folder");
    let onnx_runtime =
        managed_program(&home, "onnxruntime-directml").expect("onnxruntime-directml is installed");
    let overrides = RuntimeOverrides {
        onnx_runtime: Some(onnx_runtime.clone()),
        ..RuntimeOverrides::default()
    };
    let files = locate_runtimes(Some(&home), &overrides)
        .speaker_files()
        .expect("Kokoro is installed");
    let _kokoro = Speaker::open(files).expect("Kokoro loads");
    let parler_files =
        locate_parler(Some(&home), None, Some(&onnx_runtime)).expect("Parler-TTS is installed");
    ParlerSpeaker::open(&parler_files).expect("Parler-TTS loads after Kokoro");
}
