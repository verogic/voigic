use crate::features::voice_recipe::{Melody, MelodySource, MusicalScale};

use super::pitch_track_algorithm::PitchTrack;

/// The middle period of the voiced frames of a track, in samples.
///
/// # Parameters
///
/// - `track`: the pitch track.
///
/// # Returns
///
/// The median period, or `None` when no frame is voiced.
pub(super) fn median_period(track: &PitchTrack) -> Option<f64> {
    let mut periods: Vec<usize> = track.periods.iter().flatten().copied().collect();
    if periods.is_empty() {
        return None;
    }
    periods.sort_unstable();
    Some(periods[periods.len() / 2] as f64)
}

/// The melody as a pitch offset in semitones from the voice's middle pitch, one value for each
/// frame of the voice's pitch track.
///
/// # Parameters
///
/// - `melody`: a valid melody.
/// - `frames`: the number of frames of the voice.
/// - `frame_seconds`: the length of one frame in seconds of the original speech.
/// - `mask`: the pitch track of the other voice, for a voice melody.
///
/// # Returns
///
/// The offsets, or `None` when a voice melody has no mask or the mask has no voiced frame.
pub(super) fn melody_offsets(
    melody: &Melody,
    frames: usize,
    frame_seconds: f64,
    mask: Option<&PitchTrack>,
) -> Option<Vec<f64>> {
    let raw = match melody.source {
        MelodySource::Notes => note_offsets(melody, frames, frame_seconds),
        MelodySource::Voice => mask_offsets(mask?, frames, melody.depth.unwrap_or(100.0) / 100.0)?,
    };
    Some(glide(&raw, frame_seconds, melody.glide_ms))
}

/// Notes chosen at random from the scale, inside the range, `notes_per_second` each second.
fn note_offsets(melody: &Melody, frames: usize, frame_seconds: f64) -> Vec<f64> {
    let scale = melody.scale.unwrap_or(MusicalScale::Pentatonic);
    let half = (melody.range_semitones.unwrap_or(12.0) / 2.0).floor() as i32;
    let choices: Vec<i32> = (-half..=half)
        .filter(|offset| scale.steps().contains(&offset.rem_euclid(12)))
        .collect();
    let rate = melody.notes_per_second.unwrap_or(4.0);
    let mut random = SplitMix64(u64::from(melody.seed.unwrap_or(0)));
    let mut notes: Vec<f64> = Vec::new();
    (0..frames)
        .map(|frame| {
            let index = (frame as f64 * frame_seconds * rate).floor() as usize;
            while notes.len() <= index {
                let pick = (random.next() % choices.len() as u64) as usize;
                notes.push(f64::from(choices[pick]));
            }
            notes[index]
        })
        .collect()
}

/// The pitch line of the other voice, in semitones from its own middle pitch, stretched to the
/// length of this voice. Unvoiced frames keep the last voiced value.
fn mask_offsets(mask: &PitchTrack, frames: usize, depth: f64) -> Option<Vec<f64>> {
    let middle = median_period(mask)?;
    let first = mask.periods.iter().flatten().next().copied()? as f64;
    let mut last = 12.0 * (middle / first).log2();
    let line: Vec<f64> = mask
        .periods
        .iter()
        .map(|period| {
            if let Some(period) = period {
                last = 12.0 * (middle / *period as f64).log2();
            }
            last
        })
        .collect();
    Some(
        (0..frames)
            .map(|frame| line[(frame * line.len() / frames.max(1)).min(line.len() - 1)] * depth)
            .collect(),
    )
}

/// Slides between values with a one-pole filter of the glide time.
fn glide(raw: &[f64], frame_seconds: f64, glide_ms: f64) -> Vec<f64> {
    if glide_ms <= 0.0 {
        return raw.to_vec();
    }
    let keep = (-frame_seconds / (glide_ms / 1000.0)).exp();
    let mut value = raw.first().copied().unwrap_or(0.0);
    raw.iter()
        .map(|&target| {
            value = keep * value + (1.0 - keep) * target;
            value
        })
        .collect()
}

/// SplitMix64: a small random number generator that gives the same numbers on every computer.
struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notes(seed: u32) -> Melody {
        Melody {
            source: MelodySource::Notes,
            amount: 100.0,
            glide_ms: 0.0,
            seed: Some(seed),
            scale: Some(MusicalScale::Pentatonic),
            range_semitones: Some(12.0),
            notes_per_second: Some(4.0),
            voice: None,
            depth: None,
        }
    }

    #[test]
    fn notes_come_from_the_scale_change_at_the_rate_and_repeat_with_the_seed() {
        let offsets = melody_offsets(&notes(7), 200, 0.005, None).unwrap();
        assert!(offsets.iter().all(|o| (-6.0..=6.0).contains(o)
            && MusicalScale::Pentatonic
                .steps()
                .contains(&(*o as i32).rem_euclid(12))));
        assert!(offsets[..50].iter().all(|&o| o == offsets[0]));
        assert_eq!(
            offsets,
            melody_offsets(&notes(7), 200, 0.005, None).unwrap()
        );
        assert_ne!(
            offsets,
            melody_offsets(&notes(8), 200, 0.005, None).unwrap()
        );
    }

    #[test]
    fn a_voice_melody_follows_the_mask_and_holds_through_unvoiced_frames() {
        let mask = PitchTrack {
            hop: 120,
            periods: vec![Some(100), None, Some(50), Some(100)],
        };
        let melody = Melody {
            source: MelodySource::Voice,
            voice: Some("am_michael".into()),
            depth: Some(100.0),
            ..notes(0)
        };
        let offsets = melody_offsets(&melody, 8, 0.005, Some(&mask)).unwrap();
        assert_eq!(offsets, vec![0.0, 0.0, 0.0, 0.0, 12.0, 12.0, 0.0, 0.0]);
        assert!(melody_offsets(&melody, 8, 0.005, None).is_none());
    }
}
