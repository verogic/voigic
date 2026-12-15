use super::direction_contract::Direction;

/// One piece of a sentence: text to say, or a pause tag.
#[derive(Debug, Clone, PartialEq)]
pub enum SentencePart {
    /// Text to say.
    Say(String),
    /// A pause, in seconds, from a tag such as `[0.5s]`.
    Pause(f32),
}

/// One sentence: what the captions show as one cue.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sentence {
    /// The text and the pauses, in order.
    pub parts: Vec<SentencePart>,
    /// How the sentence differs from the voice, from a direction tag, if any.
    pub direction: Option<Direction>,
}

impl Sentence {
    /// The text of the sentence without the pause tags, as the captions show it.
    ///
    /// # Returns
    ///
    /// The text, with single spaces.
    pub fn text(&self) -> String {
        self.parts
            .iter()
            .filter_map(|part| match part {
                SentencePart::Say(text) => Some(text.as_str()),
                SentencePart::Pause(_) => None,
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// One block: a paragraph of the script.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Block {
    /// The sentences, in order.
    pub sentences: Vec<Sentence>,
}

impl Block {
    /// The text of the block without the pause tags.
    ///
    /// # Returns
    ///
    /// The sentences joined with one space.
    pub fn text(&self) -> String {
        self.sentences
            .iter()
            .map(Sentence::text)
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// A script split into blocks.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Script {
    /// The blocks, in order.
    pub blocks: Vec<Block>,
}
