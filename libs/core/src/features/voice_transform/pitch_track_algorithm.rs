/// The lowest pitch that the track finds, in hertz.
const MIN_PITCH_HZ: f64 = 50.0;
/// The highest pitch that the track finds, in hertz.
const MAX_PITCH_HZ: f64 = 600.0;
/// The correlation from which a frame counts as voiced.
const VOICED_CORRELATION: f64 = 0.6;
/// The level under which a frame counts as silence.
const SILENCE_RMS: f64 = 0.005;

/// The pitch period of the speech, one value for each hop.
pub(super) struct PitchTrack {
    /// The distance between two frames, in samples.
    pub hop: usize,
    /// The period of each frame in samples, or `None` when the frame is not voiced.
    pub periods: Vec<Option<usize>>,
}

impl PitchTrack {
    /// The period at one sample.
    ///
    /// # Parameters
    ///
    /// - `sample`: the sample index.
    ///
    /// # Returns
    ///
    /// The period in samples, or `None` when the speech is not voiced there.
    pub fn period_at(&self, sample: usize) -> Option<usize> {
        let frame = (sample / self.hop).min(self.periods.len().saturating_sub(1));
        self.periods.get(frame).copied().flatten()
    }
}

/// Finds the pitch period of speech every 5 ms with a normalised autocorrelation.
///
/// # Parameters
///
/// - `samples`: mono samples.
/// - `rate`: the sample rate in hertz.
///
/// # Returns
///
/// The pitch track.
pub(super) fn track_pitch(samples: &[f32], rate: f64) -> PitchTrack {
    let hop = (rate * 0.005).round() as usize;
    let min_lag = (rate / MAX_PITCH_HZ).floor() as usize;
    let max_lag = (rate / MIN_PITCH_HZ).ceil() as usize;
    let span = max_lag;
    let frames = samples.len().div_ceil(hop);
    let periods = (0..frames)
        .map(|frame| {
            // The window starts half a span before the frame, and moves back at the end.
            let room = samples.len().checked_sub(span + max_lag)?;
            let start = (frame * hop).saturating_sub(span / 2).min(room);
            let a = &samples[start..start + span];
            let energy: f64 = a.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
            if (energy / span as f64).sqrt() < SILENCE_RMS {
                return None;
            }
            let correlations: Vec<(usize, f64)> = (min_lag..=max_lag)
                .map(|lag| {
                    let b = &samples[start + lag..start + lag + span];
                    let (mut cross, mut other) = (0.0, 0.0);
                    for (&x, &y) in a.iter().zip(b) {
                        cross += f64::from(x) * f64::from(y);
                        other += f64::from(y) * f64::from(y);
                    }
                    (lag, cross / (energy * other).sqrt().max(1e-12))
                })
                .collect();
            let best = correlations
                .iter()
                .fold(0.0_f64, |best, &(_, r)| best.max(r));
            if best < VOICED_CORRELATION {
                return None;
            }
            // The first peak near the best one, so that a multiple of the period never wins.
            let mut index = correlations.iter().position(|&(_, r)| r >= 0.9 * best)?;
            while index + 1 < correlations.len()
                && correlations[index + 1].1 > correlations[index].1
            {
                index += 1;
            }
            Some(correlations[index].0)
        })
        .collect();
    PitchTrack { hop, periods }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_period_of_a_200_hz_tone_and_no_period_in_silence() {
        let rate = 24_000.0;
        let mut samples: Vec<f32> = (0..4800)
            .map(|n| {
                let t = n as f64 / rate;
                (0.4 * (2.0 * std::f64::consts::PI * 200.0 * t).sin()
                    + 0.2 * (2.0 * std::f64::consts::PI * 400.0 * t).sin()) as f32
            })
            .collect();
        samples.extend(std::iter::repeat_n(0.0, 4800));
        let track = track_pitch(&samples, rate);
        assert_eq!(track.period_at(2400), Some(120));
        assert_eq!(track.period_at(7200), None);
    }
}
