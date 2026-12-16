//! ONNX Runtime through the `ort` crate: loads the Kokoro and Parler-TTS models and runs them.
//!
//! Only this slice uses `ort`. ONNX Runtime is a library file that voigic loads at run time.

mod kokoro_model_client;
mod onnx_environment_store;
mod onnx_runtime_error;
mod parler_model_client;

pub use kokoro_model_client::{find_onnx_runtime, KokoroModel, ONNX_RUNTIME_ENV};
pub use onnx_runtime_error::OnnxRuntimeError;
pub use parler_model_client::{
    ParlerDevice, ParlerModel, PARLER_CODEBOOKS, PARLER_SAMPLE_RATE, PARLER_VOCABULARY,
};
