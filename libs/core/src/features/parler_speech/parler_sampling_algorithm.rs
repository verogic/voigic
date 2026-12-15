use crate::integrations::onnx_runtime::{PARLER_CODEBOOKS, PARLER_VOCABULARY};

/// The code that starts every codebook.
pub const START_CODE: i64 = 1025;
/// The code that ends a codebook.
pub const END_CODE: i64 = 1024;
/// The first steps, in which a codebook may not end.
const MIN_STEPS: usize = 10;

/// SplitMix64: a small random number generator that gives the same numbers on every computer.
#[derive(Debug, Clone)]
pub struct SplitMix64(pub u64);

impl SplitMix64 {
    /// The next number, from 0 (included) to 1 (excluded).
    ///
    /// # Returns
    ///
    /// The number.
    pub fn next_unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1_u64 << 53) as f64
    }
}

/// Picks a code from its scores at a temperature: higher scores are more likely.
///
/// # Parameters
///
/// - `scores`: the scores of every code.
/// - `temperature`: more than 0; lower values pick the likely codes more often.
/// - `random`: the random number generator.
///
/// # Returns
///
/// The code.
pub fn pick_code(scores: &[f32], temperature: f32, random: &mut SplitMix64) -> i64 {
    let top = scores.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let weights: Vec<f64> = scores
        .iter()
        .map(|&s| f64::from((s - top) / temperature).exp())
        .collect();
    let total: f64 = weights.iter().sum();
    let mut target = random.next_unit() * total;
    for (code, weight) in weights.iter().enumerate() {
        target -= weight;
        if target < 0.0 {
            return code as i64;
        }
    }
    (weights.len() - 1) as i64
}

/// The codes of one sentence as the decoder makes them, step by step, with the delay of the
/// codebooks: codebook `k` starts `k` steps after codebook 0.
#[derive(Debug, Clone)]
pub struct SentenceCodes {
    random: SplitMix64,
    limit: usize,
    finished: [bool; PARLER_CODEBOOKS],
    steps: Vec<[i64; PARLER_CODEBOOKS]>,
}

impl SentenceCodes {
    /// A sentence with no codes yet.
    ///
    /// # Parameters
    ///
    /// - `seed`: the seed of its random choices.
    /// - `limit`: the most steps; after them every codebook ends, so a sentence that rambles
    ///   stops.
    pub fn new(seed: u64, limit: usize) -> Self {
        Self {
            random: SplitMix64(seed),
            limit,
            finished: [false; PARLER_CODEBOOKS],
            steps: Vec::new(),
        }
    }

    /// Chooses the codes of the next step from the scores of the sentence's codebooks.
    ///
    /// # Parameters
    ///
    /// - `scores`: `PARLER_CODEBOOKS` rows of `PARLER_VOCABULARY` scores.
    /// - `temperature`: the temperature of [`pick_code`].
    ///
    /// # Returns
    ///
    /// The codes, one per codebook, that go into the next decoder step.
    pub fn choose(&mut self, scores: &[f32], temperature: f32) -> [i64; PARLER_CODEBOOKS] {
        let step = self.steps.len() + 1;
        let mut codes = [END_CODE; PARLER_CODEBOOKS];
        for (codebook, code) in codes.iter_mut().enumerate() {
            let row = &scores[codebook * PARLER_VOCABULARY..(codebook + 1) * PARLER_VOCABULARY];
            let mut row = row.to_vec();
            if step < MIN_STEPS {
                row[END_CODE as usize] = f32::NEG_INFINITY;
            }
            let picked = pick_code(&row, temperature, &mut self.random);
            *code = if self.finished[codebook] || step > self.limit {
                END_CODE
            } else if step <= codebook {
                START_CODE
            } else {
                picked
            };
            self.finished[codebook] |= *code == END_CODE;
        }
        self.steps.push(codes);
        codes
    }

    /// True when every codebook has ended.
    ///
    /// # Returns
    ///
    /// Whether the sentence is done.
    pub fn done(&self) -> bool {
        self.finished.iter().all(|&f| f)
    }

    /// The audio codes without the start and end codes, aligned across the codebooks.
    ///
    /// # Returns
    ///
    /// The codes, codebook after codebook, and the number of frames.
    pub fn audio_codes(&self) -> (Vec<i64>, usize) {
        let rows: Vec<Vec<i64>> = (0..PARLER_CODEBOOKS)
            .map(|codebook| {
                self.steps
                    .iter()
                    .map(|step| step[codebook])
                    .filter(|&c| c != START_CODE && c != END_CODE)
                    .collect()
            })
            .collect();
        let frames = rows.iter().map(Vec::len).min().unwrap_or(0);
        (
            rows.iter()
                .flat_map(|r| r[..frames].iter().copied())
                .collect(),
            frames,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_only_likely_code_and_repeats_with_the_seed() {
        let mut scores = vec![-100.0; 8];
        scores[5] = 10.0;
        assert_eq!(pick_code(&scores, 0.7, &mut SplitMix64(3)), 5);
        let flat = vec![0.0; 8];
        let a: Vec<i64> = (0..5)
            .map(|_| 0)
            .scan(SplitMix64(9), |r, _| Some(pick_code(&flat, 1.0, r)))
            .collect();
        let b: Vec<i64> = (0..5)
            .map(|_| 0)
            .scan(SplitMix64(9), |r, _| Some(pick_code(&flat, 1.0, r)))
            .collect();
        assert_eq!(a, b);
    }

    #[test]
    fn delays_the_codebooks_and_aligns_the_frames() {
        let mut sentence = SentenceCodes::new(1, 1000);
        let mut scores = vec![-100.0; PARLER_CODEBOOKS * PARLER_VOCABULARY];
        for codebook in 0..PARLER_CODEBOOKS {
            scores[codebook * PARLER_VOCABULARY + 7] = 10.0;
        }
        let first = sentence.choose(&scores, 0.7);
        assert_eq!(first[0], 7);
        assert!(first[1..].iter().all(|&c| c == START_CODE));
        for _ in 1..20 {
            sentence.choose(&scores, 0.7);
        }
        let (codes, frames) = sentence.audio_codes();
        assert_eq!(frames, 20 - (PARLER_CODEBOOKS - 1));
        assert_eq!(codes.len(), frames * PARLER_CODEBOOKS);
        assert!(!sentence.done());
    }

    #[test]
    fn ends_a_codebook_only_after_the_first_steps() {
        let mut sentence = SentenceCodes::new(1, 1000);
        let mut scores = vec![-100.0; PARLER_CODEBOOKS * PARLER_VOCABULARY];
        for codebook in 0..PARLER_CODEBOOKS {
            scores[codebook * PARLER_VOCABULARY + END_CODE as usize] = 10.0;
            scores[codebook * PARLER_VOCABULARY + 3] = 0.0;
        }
        for _ in 0..MIN_STEPS - 1 {
            assert_ne!(sentence.choose(&scores, 0.7)[0], END_CODE);
        }
        for _ in 0..PARLER_CODEBOOKS {
            sentence.choose(&scores, 0.7);
        }
        assert!(sentence.done());
    }

    #[test]
    fn ends_every_codebook_after_the_limit() {
        let mut sentence = SentenceCodes::new(1, 12);
        let scores = vec![0.0; PARLER_CODEBOOKS * PARLER_VOCABULARY];
        for _ in 0..13 {
            sentence.choose(&scores, 0.7);
        }
        assert!(sentence.done());
    }
}
