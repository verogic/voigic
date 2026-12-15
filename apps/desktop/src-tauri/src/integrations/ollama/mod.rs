//! Ollama on this computer (`127.0.0.1:11434`): the models it has, and a chat answer in a JSON
//! shape that the caller gives. Nothing leaves the computer.

mod ollama_client;

pub use ollama_client::{chat_json, model_names, OllamaError};
