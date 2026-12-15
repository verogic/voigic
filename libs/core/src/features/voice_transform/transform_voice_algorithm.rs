use crate::features::voice_recipe::VoiceTransformers;

use super::compressor_algorithm::compress;
use super::envelope_algorithm::shape_envelope;
use super::equaliser_algorithm::equalise;
use super::pitch_shift_algorithm::shift_pitch;

/// The highest peak that the transformers leave, so that a boost never clips.
const PEAK_LIMIT: f32 = 0.99;

/// Applies the voice transformers to speech, in the order pitch, formants and melody, equaliser,
/// envelope, compressor. The length stays the same, within one sample.
///
/// # Parameters
///
/// - `samples`: mono samples, from -1 to 1.
/// - `sample_rate`: the sample rate in hertz.
/// - `transformers`: valid transformers.
/// - `mask`: for a voice melody, the other voice speaking the same text at the same rate.
///   Without it a voice melody is left out.
///
/// # Returns
///
/// The transformed samples. Neutral transformers return the samples unchanged.
pub fn transform_voice(
    samples: &[f32],
    sample_rate: u32,
    transformers: &VoiceTransformers,
    mask: Option<&[f32]>,
) -> Vec<f32> {
    if transformers.is_neutral() || samples.is_empty() {
        return samples.to_vec();
    }
    let rate = f64::from(sample_rate);
    let mut out = shift_pitch(
        samples,
        rate,
        transformers.pitch_semitones,
        transformers.formant_semitones,
        transformers.melody.as_ref(),
        mask,
    );
    equalise(&mut out, rate, &transformers.equaliser_db);
    shape_envelope(&mut out, rate, transformers.attack, transformers.sustain);
    compress(&mut out, rate, transformers.compression);
    let peak = out.iter().fold(0.0_f32, |peak, s| peak.max(s.abs()));
    if peak > PEAK_LIMIT {
        let scale = PEAK_LIMIT / peak;
        out.iter_mut().for_each(|s| *s *= scale);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice_like(rate: f64, seconds: f64) -> Vec<f32> {
        (0..(rate * seconds) as usize)
            .map(|n| {
                let t = n as f64 / rate;
                let mut s = 0.0;
                for h in 1..=8 {
                    s += (2.0 * std::f64::consts::PI * 150.0 * h as f64 * t).sin() / h as f64;
                }
                (0.3 * s) as f32
            })
            .collect()
    }

    #[test]
    fn neutral_transformers_change_nothing() {
        let speech = voice_like(24_000.0, 0.2);
        assert_eq!(
            transform_voice(&speech, 24_000, &VoiceTransformers::default(), None),
            speech
        );
    }

    #[test]
    fn every_transformer_together_keeps_the_length_and_stays_below_clipping() {
        let speech = voice_like(24_000.0, 0.5);
        let transformers = VoiceTransformers {
            pitch_semitones: 5.0,
            formant_semitones: -3.0,
            equaliser_db: [12.0, 12.0, 12.0, 12.0, 12.0],
            attack: 80.0,
            sustain: 60.0,
            compression: 70.0,
            melody: None,
        };
        let out = transform_voice(&speech, 24_000, &transformers, None);
        assert!(out.len().abs_diff(speech.len()) <= 1);
        assert!(out.iter().all(|s| s.abs() <= PEAK_LIMIT));
        assert_eq!(out, transform_voice(&speech, 24_000, &transformers, None));
    }
}
