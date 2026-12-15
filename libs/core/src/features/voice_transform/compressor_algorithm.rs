/// A compressor whose threshold and ratio both follow one amount, with the make-up gain that
/// brings the loudest part back to its level.
///
/// At 100 the threshold is 24 dB under the peak and the ratio is 6:1.
///
/// # Parameters
///
/// - `samples`: mono samples, changed in place.
/// - `rate`: the sample rate in hertz.
/// - `amount`: from 0 (none) to 100.
pub(super) fn compress(samples: &mut [f32], rate: f64, amount: f64) {
    let peak = samples
        .iter()
        .fold(0.0_f64, |p, &s| p.max(f64::from(s.abs())));
    if amount == 0.0 || peak == 0.0 {
        return;
    }
    let threshold_db = 20.0 * peak.log10() - 0.24 * amount;
    let ratio = 1.0 + 0.05 * amount;
    let release = (-1.0 / (rate * 0.08)).exp();
    let mut level = 0.0_f64;
    for sample in samples.iter_mut() {
        // The level jumps to each peak at once, so no syllable start gets past the compressor.
        level = f64::from(sample.abs()).max(release * level);
        let over = 20.0 * level.max(1e-9).log10() - threshold_db;
        if over > 0.0 {
            let reduction_db = over * (1.0 - 1.0 / ratio);
            *sample = (f64::from(*sample) * 10_f64.powf(-reduction_db / 20.0)) as f32;
        }
    }
    // The reduction at the peak itself, given back to every sample.
    let makeup = 10_f64.powf(0.24 * amount * (1.0 - 1.0 / ratio) / 20.0) as f32;
    samples.iter_mut().for_each(|s| *s *= makeup);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brings_the_quiet_part_closer_to_the_loud_part_and_keeps_the_peak() {
        let mut samples: Vec<f32> = (0..9600)
            .map(|n| {
                let level = if n < 4800 { 0.8 } else { 0.1 };
                (level * (n as f64 * 0.2).sin()) as f32
            })
            .collect();
        let quiet_before = samples[7200..].iter().fold(0.0_f32, |p, s| p.max(s.abs()));
        compress(&mut samples, 24_000.0, 100.0);
        let loud = samples[..4800].iter().fold(0.0_f32, |p, s| p.max(s.abs()));
        let quiet = samples[7200..].iter().fold(0.0_f32, |p, s| p.max(s.abs()));
        assert!((loud - 0.8).abs() < 0.01);
        assert!(quiet > quiet_before * 2.0);
    }
}
