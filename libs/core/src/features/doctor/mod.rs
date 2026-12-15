//! Finds what voigic needs on this computer (the Kokoro model and voices, ONNX Runtime and
//! espeak-ng), reports what is missing, and runs the device check: a short test sentence whose
//! audio must not be silent.

mod device_check_use_case;
mod doctor_error;
mod doctor_report_contract;
mod locate_runtimes_use_case;
mod silence_policy;

pub use device_check_use_case::{
    check_speaker, device_check, DEVICE_CHECK_SENTENCE, DEVICE_CHECK_VOICE,
};
pub use doctor_error::DoctorError;
pub use doctor_report_contract::{DeviceCheck, DoctorReport, Origin, RuntimeStatus};
pub use locate_runtimes_use_case::{
    locate_runtimes, LocatedRuntimes, RuntimeOverrides, MODEL_DIR_ENV, MODEL_FILE, VOICES_FILE,
};
pub use silence_policy::{is_silent, SILENCE_PEAK};
