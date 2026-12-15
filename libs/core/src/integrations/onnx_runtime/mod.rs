//! ONNX Runtime through the `ort` crate: loads the Kokoro model and runs it.
//!
//! Only this slice uses `ort`. ONNX Runtime is a library file that voigic loads at run time.

mod kokoro_model_client;
mod onnx_runtime_error;

pub use kokoro_model_client::{find_onnx_runtime, KokoroModel, ONNX_RUNTIME_ENV};
pub use onnx_runtime_error::OnnxRuntimeError;
