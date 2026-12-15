use std::f64::consts::PI;

use crate::features::voice_recipe::Melody;

use super::melody_contour_algorithm::{median_period, melody_offsets};
use super::pitch_track_algorithm::{track_pitch, PitchTrack};
use super::resample_algorithm::resample;

/// One analysis mark: a point in the source, its period and whether it is voiced.
#[derive(Clone, Copy)]
struct Mark {
    position: usize,
    period: usize,
    voiced: bool,
}

/// Shifts the pitch and the formants of speech, and keeps its length.
///
/// The pitch shift is TD-PSOLA: grains of two pitch periods, taken at each period of the
/// source and added again closer together (higher) or further apart (lower). The grains keep
/// their shape, so the formants stay. A formant shift first reads the speech faster or slower,
/// which moves everything, then PSOLA brings the pitch and the length back.
///
/// # Parameters
///
/// - `samples`: mono samples.
/// - `rate`: the sample rate in hertz.
/// - `pitch_semitones`: the pitch shift.
/// - `formant_semitones`: the formant shift.
/// - `melody`: a melody that the pitch follows, or none.
/// - `mask`: the other voice's samples, for a voice melody.
///
/// # Returns
///
/// The shifted samples, the same length within one sample.
pub(super) fn shift_pitch(
    samples: &[f32],
    rate: f64,
    pitch_semitones: f64,
    formant_semitones: f64,
    melody: Option<&Melody>,
    mask: Option<&[f32]>,
) -> Vec<f32> {
    if pitch_semitones == 0.0 && formant_semitones == 0.0 && melody.is_none() {
        return samples.to_vec();
    }
    let pitch = 2_f64.powf(pitch_semitones / 12.0);
    let formant = 2_f64.powf(formant_semitones / 12.0);
    let source = if formant_semitones == 0.0 {
        samples.to_vec()
    } else {
        resample(samples, formant)
    };
    let track = track_pitch(&source, rate);
    let follow = melody.and_then(|melody| {
        let mask_track = mask.map(|mask| track_pitch(mask, rate));
        let frame_seconds = track.hop as f64 * formant / rate;
        let offsets = melody_offsets(
            melody,
            track.periods.len(),
            frame_seconds,
            mask_track.as_ref(),
        )?;
        Some((offsets, median_period(&track)?, melody.amount / 100.0))
    });
    let mut out = psola(
        &source,
        &track,
        |position| {
            let Some((offsets, middle, amount)) = &follow else {
                return pitch / formant;
            };
            let Some(period) = track.period_at(position as usize) else {
                return pitch / formant;
            };
            let frame = (position as usize / track.hop).min(offsets.len() - 1);
            let target = middle / 2_f64.powf(offsets[frame] / 12.0);
            pitch / formant * (period as f64 / target).powf(*amount)
        },
        formant,
    );
    out.resize(samples.len(), 0.0);
    out
}

/// Places the analysis marks: one at each pitch period on the positive peak of the wave where
/// the speech is voiced, and one every hop where it is not.
fn analysis_marks(samples: &[f32], track: &PitchTrack) -> Vec<Mark> {
    let mut marks = Vec::new();
    let mut position = 0;
    while position < samples.len() {
        let mark = match track.period_at(position) {
            Some(period) => Mark {
                position,
                period,
                voiced: true,
            },
            None => Mark {
                position,
                period: track.hop,
                voiced: false,
            },
        };
        marks.push(mark);
        position = if mark.voiced {
            let from = position + mark.period * 3 / 4;
            let to = (position + mark.period * 5 / 4).min(samples.len());
            (from..to)
                .max_by(|&a, &b| samples[a].total_cmp(&samples[b]).then(b.cmp(&a)))
                .unwrap_or(samples.len())
        } else {
            position + mark.period
        };
    }
    marks
}

/// Pitch-synchronous overlap-add.
///
/// # Parameters
///
/// - `samples`: the source.
/// - `track`: its pitch track.
/// - `ratio`: the pitch ratio at a source position in samples (2 is an octave up).
/// - `stretch`: the length of the result divided by the length of the source.
///
/// # Returns
///
/// The result, `stretch` times as long as the source.
pub(super) fn psola(
    samples: &[f32],
    track: &PitchTrack,
    ratio: impl Fn(f64) -> f64,
    stretch: f64,
) -> Vec<f32> {
    let marks = analysis_marks(samples, track);
    let length = (samples.len() as f64 * stretch).round() as usize;
    let mut sum = vec![0.0_f64; length];
    let mut weight = vec![0.0_f64; length];
    let mut time = 0.0_f64;
    while (time as usize) < length && !marks.is_empty() {
        let source = time / stretch;
        let next = marks.partition_point(|mark| (mark.position as f64) < source);
        let mark = match (next.checked_sub(1).map(|i| marks[i]), marks.get(next)) {
            (Some(before), Some(&after)) => {
                if source - before.position as f64 <= after.position as f64 - source {
                    before
                } else {
                    after
                }
            }
            (Some(before), None) => before,
            (None, Some(&after)) => after,
            (None, None) => break,
        };
        let period = mark.period as isize;
        let centre = time.round() as isize;
        for offset in -period..period {
            let from = mark.position as isize + offset;
            let to = centre + offset;
            if from < 0 || from as usize >= samples.len() || to < 0 || to as usize >= length {
                continue;
            }
            let window = 0.5 - 0.5 * (PI * (offset + period) as f64 / period as f64).cos();
            sum[to as usize] += window * f64::from(samples[from as usize]);
            weight[to as usize] += window;
        }
        time += if mark.voiced {
            mark.period as f64 / ratio(source).max(0.25)
        } else {
            mark.period as f64
        };
    }
    sum.iter()
        .zip(&weight)
        .map(|(&s, &w)| (s / w.max(0.5)) as f32)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f64, rate: f64, count: usize) -> Vec<f32> {
        (0..count)
            .map(|n| {
                let t = n as f64 / rate;
                (0.4 * (2.0 * PI * hz * t).sin() + 0.2 * (2.0 * PI * 2.0 * hz * t).sin()) as f32
            })
            .collect()
    }

    fn period_in_the_middle(samples: &[f32], rate: f64) -> Option<usize> {
        track_pitch(samples, rate).period_at(samples.len() / 2)
    }

    #[test]
    fn an_octave_up_halves_the_period_and_keeps_the_length() {
        let rate = 24_000.0;
        let source = tone(150.0, rate, 12_000);
        let out = shift_pitch(&source, rate, 12.0, 0.0, None, None);
        assert_eq!(out.len(), source.len());
        assert_eq!(period_in_the_middle(&source, rate), Some(160));
        let period = period_in_the_middle(&out, rate).expect("voiced");
        assert!((78..=82).contains(&period), "period {period}");
    }

    #[test]
    fn a_formant_shift_keeps_the_pitch() {
        let rate = 24_000.0;
        let source = tone(150.0, rate, 12_000);
        let out = shift_pitch(&source, rate, 0.0, 4.0, None, None);
        assert_eq!(out.len(), source.len());
        let period = period_in_the_middle(&out, rate).expect("voiced");
        assert!((157..=163).contains(&period), "period {period}");
    }
}
