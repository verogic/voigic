use super::narration_contract::{BlockAudio, BlockTiming, Narration, SentenceTiming};
use super::pause_policy::{pause_samples, PARAGRAPH_PAUSE_SECONDS};

/// Joins the audio of the blocks with a paragraph pause between them, and moves the sentence
/// times to the time line of the whole narration.
///
/// # Parameters
///
/// - `blocks`: the blocks, in order. They have the same sample rate.
/// - `sample_rate`: the sample rate, used when `blocks` is empty.
///
/// # Returns
///
/// The narration.
pub fn assemble_narration(blocks: &[BlockAudio], sample_rate: u32) -> Narration {
    let sample_rate = blocks
        .first()
        .map_or(sample_rate, |block| block.sample_rate);
    let gap = pause_samples(PARAGRAPH_PAUSE_SECONDS, sample_rate);
    let mut samples = Vec::new();
    let mut timings = Vec::with_capacity(blocks.len());
    for (index, block) in blocks.iter().enumerate() {
        if index > 0 {
            samples.resize(samples.len() + gap, 0.0);
        }
        let offset = samples.len();
        samples.extend_from_slice(&block.samples);
        let sentences: Vec<SentenceTiming> = block
            .sentences
            .iter()
            .map(|sentence| SentenceTiming {
                text: sentence.text.clone(),
                start: sentence.start + offset,
                end: sentence.end + offset,
            })
            .collect();
        timings.push(BlockTiming {
            text: sentences
                .iter()
                .map(|sentence| sentence.text.as_str())
                .collect::<Vec<_>>()
                .join(" "),
            start: sentences.first().map_or(offset, |sentence| sentence.start),
            end: sentences.last().map_or(offset, |sentence| sentence.end),
            sentences,
        });
    }
    Narration {
        samples,
        sample_rate,
        blocks: timings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(length: usize, sentences: &[(&str, usize, usize)]) -> BlockAudio {
        BlockAudio {
            samples: vec![0.5; length],
            sample_rate: 100,
            sentences: sentences
                .iter()
                .map(|(text, start, end)| SentenceTiming {
                    text: (*text).to_owned(),
                    start: *start,
                    end: *end,
                })
                .collect(),
        }
    }

    #[test]
    fn puts_a_paragraph_pause_between_blocks_and_moves_the_times() {
        let narration = assemble_narration(
            &[
                block(50, &[("One.", 0, 20), ("Two.", 30, 50)]),
                block(10, &[("Three.", 0, 10)]),
            ],
            24_000,
        );
        assert_eq!(narration.samples.len(), 50 + 80 + 10);
        assert_eq!(narration.samples[60], 0.0);
        assert_eq!(narration.blocks[0].text, "One. Two.");
        assert_eq!(
            (narration.blocks[0].start, narration.blocks[0].end),
            (0, 50)
        );
        assert_eq!(narration.blocks[1].sentences[0].start, 130);
        assert_eq!(narration.blocks[1].end, 140);
    }

    #[test]
    fn an_empty_list_gives_an_empty_narration() {
        let narration = assemble_narration(&[], 24_000);
        assert!(narration.samples.is_empty());
        assert_eq!(narration.sample_rate, 24_000);
    }
}
