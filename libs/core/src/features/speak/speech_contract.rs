/// The sample rate of Kokoro v1.0, in hertz.
pub const SAMPLE_RATE: u32 = 24_000;

/// The audio of one block, with the phonemes it was made from.
#[derive(Debug, Clone, PartialEq)]
pub struct Speech {
    /// Mono samples, from -1 to 1, at [`SAMPLE_RATE`].
    pub samples: Vec<f32>,
    /// The sample rate in hertz.
    pub sample_rate: u32,
    /// The phonemes that the model spoke.
    pub phonemes: String,
}
