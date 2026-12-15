use std::f64::consts::PI;

use crate::features::voice_recipe::EQUALISER_BANDS_HZ;

/// The width of the three middle bands.
const PEAK_Q: f64 = 1.0;

/// The coefficients of one biquad filter, divided by `a0`.
struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
}

impl Biquad {
    /// A filter of the Audio EQ Cookbook (Robert Bristow-Johnson): a low shelf for the first
    /// band, a high shelf for the last and a peak for the others.
    fn for_band(band: usize, gain_db: f64, rate: f64) -> Biquad {
        let a = 10_f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * EQUALISER_BANDS_HZ[band] / rate;
        let (sin, cos) = w0.sin_cos();
        let [b0, b1, b2, a0, a1, a2] = if band == 0 || band == EQUALISER_BANDS_HZ.len() - 1 {
            let root = 2.0 * a.sqrt() * sin / 2.0 * 2_f64.sqrt();
            let sign = if band == 0 { 1.0 } else { -1.0 };
            [
                a * ((a + 1.0) - sign * (a - 1.0) * cos + root),
                sign * 2.0 * a * ((a - 1.0) - sign * (a + 1.0) * cos),
                a * ((a + 1.0) - sign * (a - 1.0) * cos - root),
                (a + 1.0) + sign * (a - 1.0) * cos + root,
                -sign * 2.0 * ((a - 1.0) + sign * (a + 1.0) * cos),
                (a + 1.0) + sign * (a - 1.0) * cos - root,
            ]
        } else {
            let alpha = sin / (2.0 * PEAK_Q);
            [
                1.0 + alpha * a,
                -2.0 * cos,
                1.0 - alpha * a,
                1.0 + alpha / a,
                -2.0 * cos,
                1.0 - alpha / a,
            ]
        };
        Biquad {
            b: [b0 / a0, b1 / a0, b2 / a0],
            a: [a1 / a0, a2 / a0],
        }
    }

    fn run(&self, samples: &mut [f32]) {
        let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
        for sample in samples.iter_mut() {
            let x0 = f64::from(*sample);
            let y0 =
                self.b[0] * x0 + self.b[1] * x1 + self.b[2] * x2 - self.a[0] * y1 - self.a[1] * y2;
            (x2, x1, y2, y1) = (x1, x0, y1, y0);
            *sample = y0 as f32;
        }
    }
}

/// Applies the five-band equaliser of [`EQUALISER_BANDS_HZ`].
///
/// # Parameters
///
/// - `samples`: mono samples, changed in place.
/// - `rate`: the sample rate in hertz.
/// - `gains_db`: the gain of each band in decibels. A band at 0 is skipped.
pub(super) fn equalise(samples: &mut [f32], rate: f64, gains_db: &[f64; 5]) {
    for (band, &gain) in gains_db.iter().enumerate() {
        if gain != 0.0 {
            Biquad::for_band(band, gain, rate).run(samples);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms_after(hz: f64, gains: [f64; 5]) -> f64 {
        let rate = 24_000.0;
        let mut samples: Vec<f32> = (0..24_000)
            .map(|n| (0.1 * (2.0 * PI * hz * n as f64 / rate).sin()) as f32)
            .collect();
        equalise(&mut samples, rate, &gains);
        let tail = &samples[12_000..];
        (tail.iter().map(|&s| f64::from(s).powi(2)).sum::<f64>() / tail.len() as f64).sqrt()
    }

    #[test]
    fn each_band_gives_its_gain_at_its_frequency() {
        let flat = rms_after(1500.0, [0.0; 5]);
        let mid = rms_after(1500.0, [0.0, 0.0, 6.0, 0.0, 0.0]);
        assert!((20.0 * (mid / flat).log10() - 6.0).abs() < 0.3);
        let low = rms_after(40.0, [-12.0, 0.0, 0.0, 0.0, 0.0]) / rms_after(40.0, [0.0; 5]);
        assert!((20.0 * low.log10() + 12.0).abs() < 1.0);
        let high = rms_after(11_000.0, [0.0, 0.0, 0.0, 0.0, 9.0]) / rms_after(11_000.0, [0.0; 5]);
        assert!((20.0 * high.log10() - 9.0).abs() < 1.0);
    }
}
