use super::voice_recipe_contract::BlendEntry;

/// Normalises the blend weights to a sum of 1, in the order of the recipe.
///
/// The division is in `f64` and the result is rounded once to `f32`, as numpy rounds a Python
/// float that multiplies a `float32` array.
///
/// # Parameters
///
/// - `blend`: the blend of a valid recipe (weights more than 0).
///
/// # Returns
///
/// Each voice name with its normalised weight.
pub fn normalise_blend(blend: &[BlendEntry]) -> Vec<(String, f32)> {
    let sum: f64 = blend.iter().map(|entry| entry.weight).sum();
    blend
        .iter()
        .map(|entry| (entry.voice.clone(), (entry.weight / sum) as f32))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_the_weights_sum_to_one() {
        let blend = [
            BlendEntry {
                voice: "a".into(),
                weight: 4.0,
            },
            BlendEntry {
                voice: "b".into(),
                weight: 1.0,
            },
        ];
        assert_eq!(
            normalise_blend(&blend),
            vec![("a".into(), 0.8), ("b".into(), 0.2)]
        );
    }
}
