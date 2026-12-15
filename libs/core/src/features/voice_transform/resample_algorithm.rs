/// Reads the samples at `step` times their speed, with Catmull-Rom interpolation. A step above 1
/// makes the sound shorter and higher, below 1 longer and lower.
///
/// # Parameters
///
/// - `samples`: the samples.
/// - `step`: the read speed, more than 0.
///
/// # Returns
///
/// About `samples.len() / step` samples.
pub(super) fn resample(samples: &[f32], step: f64) -> Vec<f32> {
    let at = |i: isize| -> f64 {
        let i = i.clamp(0, samples.len() as isize - 1);
        f64::from(samples[i as usize])
    };
    let count = (samples.len() as f64 / step).floor() as usize;
    (0..count)
        .map(|n| {
            let position = n as f64 * step;
            let i = position.floor() as isize;
            let f = position - i as f64;
            let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            let value = p1
                + 0.5
                    * f
                    * (p2 - p0
                        + f * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3
                            + f * (3.0 * (p1 - p2) + p3 - p0)));
            value as f32
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_of_two_keeps_every_second_sample() {
        assert_eq!(resample(&[0.0, 1.0, 2.0, 3.0], 2.0), vec![0.0, 2.0]);
    }
}
