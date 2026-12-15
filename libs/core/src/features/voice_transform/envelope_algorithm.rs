/// The most that the envelope raises or lowers the level, in decibels.
const MAX_GAIN_DB: f64 = 12.0;

/// An envelope follower: it rises with the attack time and falls with the release time.
struct Follower {
    attack: f64,
    release: f64,
    level: f64,
}

impl Follower {
    fn new(rate: f64, attack_ms: f64, release_ms: f64) -> Follower {
        let coefficient = |ms: f64| (-1.0 / (rate * ms / 1000.0)).exp();
        Follower {
            attack: coefficient(attack_ms),
            release: coefficient(release_ms),
            level: 0.0,
        }
    }

    fn next(&mut self, input: f64) -> f64 {
        let c = if input > self.level {
            self.attack
        } else {
            self.release
        };
        self.level = c * self.level + (1.0 - c) * input;
        self.level
    }
}

/// A transient shaper. It compares a fast and a slow follower to find the start of each
/// syllable (the attack), and a long and a short release to find the tail of each vowel (the
/// sustain), then raises or lowers each part.
///
/// # Parameters
///
/// - `samples`: mono samples, changed in place.
/// - `rate`: the sample rate in hertz.
/// - `attack`: from -100 (soft consonants) to 100 (sharp consonants).
/// - `sustain`: from -100 (dry, short vowels) to 100 (full, long vowels).
pub(super) fn shape_envelope(samples: &mut [f32], rate: f64, attack: f64, sustain: f64) {
    if attack == 0.0 && sustain == 0.0 {
        return;
    }
    let mut fast = Follower::new(rate, 1.0, 40.0);
    let mut slow = Follower::new(rate, 25.0, 40.0);
    let mut long = Follower::new(rate, 1.0, 300.0);
    let mut short = Follower::new(rate, 1.0, 40.0);
    let ratio_db = |a: f64, b: f64| (20.0 * ((a + 1e-6) / (b + 1e-6)).log10()).max(0.0);
    for sample in samples.iter_mut() {
        let level = f64::from(sample.abs());
        let transient = ratio_db(fast.next(level), slow.next(level));
        let tail = ratio_db(long.next(level), short.next(level));
        let gain_db =
            (attack / 100.0 * transient + sustain / 100.0 * tail).clamp(-MAX_GAIN_DB, MAX_GAIN_DB);
        *sample = (f64::from(*sample) * 10_f64.powf(gain_db / 20.0)) as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tone that starts at once and fades out, like a syllable.
    fn syllable() -> Vec<f32> {
        (0..4800)
            .map(|n| {
                let fade = (-(n as f64) / 1200.0).exp();
                (0.5 * fade * (n as f64 * 0.1).sin()) as f32
            })
            .collect()
    }

    fn peak(samples: &[f32]) -> f32 {
        samples.iter().fold(0.0, |p, s| p.max(s.abs()))
    }

    #[test]
    fn attack_raises_the_start_and_sustain_raises_the_tail() {
        let source = syllable();
        let mut sharp = source.clone();
        shape_envelope(&mut sharp, 24_000.0, 100.0, 0.0);
        assert!(peak(&sharp[..240]) > peak(&source[..240]) * 1.2);
        let mut full = source.clone();
        shape_envelope(&mut full, 24_000.0, 0.0, 100.0);
        assert!(peak(&full[3600..]) > peak(&source[3600..]) * 1.2);
        let mut dry = source.clone();
        shape_envelope(&mut dry, 24_000.0, 0.0, -100.0);
        assert!(peak(&dry[3600..]) < peak(&source[3600..]) * 0.8);
    }
}
