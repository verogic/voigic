/// The timing of one sentence, in samples.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentenceTiming {
    /// The text of the sentence, as the captions show it.
    pub text: String,
    /// The first sample of the speech.
    pub start: usize,
    /// The sample after the last sample of the speech.
    pub end: usize,
}

/// The audio of one block, with sentence times from the start of the block.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockAudio {
    /// Mono samples at the narration's sample rate.
    pub samples: Vec<f32>,
    /// The sample rate in hertz.
    pub sample_rate: u32,
    /// The sentences, with times from the start of the block.
    pub sentences: Vec<SentenceTiming>,
}

/// The timing of one block in the whole narration, in samples.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockTiming {
    /// The text of the block.
    pub text: String,
    /// The first sample of the block's first sentence.
    pub start: usize,
    /// The sample after the block's last sentence.
    pub end: usize,
    /// The sentences, with times from the start of the narration.
    pub sentences: Vec<SentenceTiming>,
}

/// A whole narration: the audio and the timing of each block and sentence.
#[derive(Debug, Clone, PartialEq)]
pub struct Narration {
    /// Mono samples, from -1 to 1.
    pub samples: Vec<f32>,
    /// The sample rate in hertz.
    pub sample_rate: u32,
    /// The blocks, in order.
    pub blocks: Vec<BlockTiming>,
}

impl Narration {
    /// The length of the narration.
    ///
    /// # Returns
    ///
    /// The length in seconds.
    pub fn seconds(&self) -> f64 {
        self.samples.len() as f64 / f64::from(self.sample_rate)
    }
}
