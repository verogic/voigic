use std::f64::consts::PI;

/// The half width of the filter, in input samples.
const HALF_WIDTH: f64 = 48.0;

/// Converts audio from one sample rate to a lower one, with a low-pass filter below the new
/// Nyquist frequency so that no high sound folds back as noise.
///
/// # Parameters
///
/// - `samples`: the audio.
/// - `from`: its sample rate, in hertz.
/// - `to`: the new sample rate, lower than `from`.
///
/// # Returns
///
/// The audio at `to`.
pub fn downsample(samples: &[f32], from: u32, to: u32) -> Vec<f32> {
    let step = f64::from(from) / f64::from(to);
    let cutoff = 0.45 / step;
    let count = (samples.len() as f64 / step).floor() as usize;
    (0..count)
        .map(|n| {
            let centre = n as f64 * step;
            let first = (centre - HALF_WIDTH).ceil().max(0.0) as usize;
            let last =
                ((centre + HALF_WIDTH).floor() as usize).min(samples.len().saturating_sub(1));
            let mut sum = 0.0;
            for (k, &sample) in samples.iter().enumerate().take(last + 1).skip(first) {
                let distance = k as f64 - centre;
                let x = 2.0 * cutoff * distance;
                let sinc = if x.abs() < 1e-9 {
                    1.0
                } else {
                    (PI * x).sin() / (PI * x)
                };
                let window = 0.42
                    + 0.5 * (PI * distance / HALF_WIDTH).cos()
                    + 0.08 * (2.0 * PI * distance / HALF_WIDTH).cos();
                sum += f64::from(sample) * 2.0 * cutoff * sinc * window;
            }
            sum as f32
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f64, rate: u32, seconds: f64) -> Vec<f32> {
        (0..(f64::from(rate) * seconds) as usize)
            .map(|n| (2.0 * PI * hz * n as f64 / f64::from(rate)).sin() as f32)
            .collect()
    }

    fn rms(samples: &[f32]) -> f64 {
        (samples.iter().map(|&s| f64::from(s).powi(2)).sum::<f64>() / samples.len() as f64).sqrt()
    }

    #[test]
    fn keeps_speech_and_removes_sound_above_the_new_nyquist() {
        let low = downsample(&tone(1000.0, 44_100, 0.5), 44_100, 24_000);
        assert_eq!(low.len(), 12_000);
        assert!((rms(&low[200..11_800]) - 0.707).abs() < 0.02);
        let high = downsample(&tone(16_000.0, 44_100, 0.5), 44_100, 24_000);
        assert!(rms(&high[200..11_800]) < 0.01);
    }
}
