//! Text to audio for one block: the phonemes, the model run and the audio.
//!
//! The steps follow kokoro-onnx 0.6.1 with phonemizer 3.6, so that a recipe gives the same
//! samples as kokoro-onnx with the same blend: punctuation kept around espeak-ng, the Kokoro
//! vocabulary, the style row for the token count, and the silence trim of librosa.

mod espeak_output_mapper;
mod kokoro_vocabulary_config;
mod model_checksum_use_case;
mod phonemize_use_case;
mod punctuation_chunks_algorithm;
mod speak_error;
mod speaker_use_case;
mod speech_contract;
mod tokenize_phonemes_algorithm;
mod trim_silence_algorithm;

pub use model_checksum_use_case::file_sha256;
pub use phonemize_use_case::{phonemize, PhonemizeError};
pub use speak_error::SpeakError;
pub use speaker_use_case::{Speaker, SpeakerFiles, MAX_PHONEMES};
pub use speech_contract::{Speech, SAMPLE_RATE};
pub use tokenize_phonemes_algorithm::tokenize_phonemes;
pub use trim_silence_algorithm::trim_silence;
