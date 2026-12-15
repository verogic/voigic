use crate::features::narration::Narration;

/// A sample position as `HH:MM:SS` plus milliseconds, with the given separator.
fn timestamp(sample: usize, sample_rate: u32, separator: char) -> String {
    let millis = (sample as u64 * 1000 + u64::from(sample_rate) / 2) / u64::from(sample_rate);
    let (hours, rest) = (millis / 3_600_000, millis % 3_600_000);
    let (minutes, rest) = (rest / 60_000, rest % 60_000);
    let (seconds, millis) = (rest / 1000, rest % 1000);
    format!("{hours:02}:{minutes:02}:{seconds:02}{separator}{millis:03}")
}

/// A sample position in seconds, rounded to milliseconds.
fn seconds(sample: usize, sample_rate: u32) -> f64 {
    (sample as f64 / f64::from(sample_rate) * 1000.0).round() / 1000.0
}

/// The narration's captions as WebVTT, one cue for each sentence.
///
/// # Parameters
///
/// - `narration`: the narration.
///
/// # Returns
///
/// The WebVTT text.
pub fn webvtt(narration: &Narration) -> String {
    let mut out = String::from("WEBVTT\n");
    for sentence in narration.blocks.iter().flat_map(|block| &block.sentences) {
        out.push_str(&format!(
            "\n{} --> {}\n{}\n",
            timestamp(sentence.start, narration.sample_rate, '.'),
            timestamp(sentence.end, narration.sample_rate, '.'),
            sentence.text
        ));
    }
    out
}

/// The narration's captions as SRT, one numbered cue for each sentence.
///
/// # Parameters
///
/// - `narration`: the narration.
///
/// # Returns
///
/// The SRT text.
pub fn srt(narration: &Narration) -> String {
    narration
        .blocks
        .iter()
        .flat_map(|block| &block.sentences)
        .enumerate()
        .map(|(index, sentence)| {
            format!(
                "{}\n{} --> {}\n{}\n",
                index + 1,
                timestamp(sentence.start, narration.sample_rate, ','),
                timestamp(sentence.end, narration.sample_rate, ','),
                sentence.text
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The plain transcript: one paragraph for each block.
///
/// # Parameters
///
/// - `narration`: the narration.
///
/// # Returns
///
/// The text, with a blank line between blocks.
pub fn transcript(narration: &Narration) -> String {
    let mut out = narration
        .blocks
        .iter()
        .map(|block| block.text.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");
    out.push('\n');
    out
}

/// The timing JSON (`voigic.timing/1`): each block and sentence with its start and end in
/// seconds.
///
/// # Parameters
///
/// - `narration`: the narration.
///
/// # Returns
///
/// The JSON value.
pub fn timing_json(narration: &Narration) -> serde_json::Value {
    let rate = narration.sample_rate;
    serde_json::json!({
        "format": "voigic.timing/1",
        "sampleRate": rate,
        "seconds": seconds(narration.samples.len(), rate),
        "blocks": narration.blocks.iter().enumerate().map(|(index, block)| serde_json::json!({
            "index": index + 1,
            "text": block.text,
            "start": seconds(block.start, rate),
            "end": seconds(block.end, rate),
            "sentences": block.sentences.iter().enumerate().map(|(number, sentence)| serde_json::json!({
                "index": number + 1,
                "text": sentence.text,
                "start": seconds(sentence.start, rate),
                "end": seconds(sentence.end, rate),
            })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::narration::{BlockTiming, SentenceTiming};

    fn narration() -> Narration {
        let sentence = |text: &str, start, end| SentenceTiming {
            text: text.to_owned(),
            start,
            end,
        };
        Narration {
            samples: vec![0.0; 1000 * 3700 + 50],
            sample_rate: 1000,
            blocks: vec![
                BlockTiming {
                    text: "One. Two.".to_owned(),
                    start: 0,
                    end: 2500,
                    sentences: vec![sentence("One.", 0, 1234), sentence("Two.", 1500, 2500)],
                },
                BlockTiming {
                    text: "Three.".to_owned(),
                    start: 3_661_001,
                    end: 3_662_000,
                    sentences: vec![sentence("Three.", 3_661_001, 3_662_000)],
                },
            ],
        }
    }

    #[test]
    fn writes_webvtt_with_one_cue_for_each_sentence() {
        assert_eq!(
            webvtt(&narration()),
            "WEBVTT\n\n00:00:00.000 --> 00:00:01.234\nOne.\n\n00:00:01.500 --> 00:00:02.500\nTwo.\n\n01:01:01.001 --> 01:01:02.000\nThree.\n"
        );
    }

    #[test]
    fn writes_numbered_srt_cues_with_commas() {
        let srt = srt(&narration());
        assert!(srt.starts_with("1\n00:00:00,000 --> 00:00:01,234\nOne.\n\n2\n"));
        assert!(srt.ends_with("3\n01:01:01,001 --> 01:01:02,000\nThree.\n"));
    }

    #[test]
    fn writes_the_transcript_and_the_timing() {
        assert_eq!(transcript(&narration()), "One. Two.\n\nThree.\n");
        let timing = timing_json(&narration());
        assert_eq!(timing["format"], "voigic.timing/1");
        assert_eq!(timing["blocks"][0]["sentences"][1]["start"], 1.5);
        assert_eq!(timing["blocks"][1]["index"], 2);
        assert_eq!(timing["seconds"], 3700.05);
    }
}
