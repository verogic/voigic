use crate::features::voice_recipe::MusicalScale;

/// What a direction does to the melody of its sentence.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum MelodyDirection {
    /// The recipe's melody, if any, stays.
    #[default]
    Keep,
    /// The sentence has no melody.
    Off,
    /// The sentence follows notes of a scale.
    Notes {
        /// The scale.
        scale: MusicalScale,
        /// The span of the notes in semitones.
        range_semitones: f64,
        /// How many notes come each second.
        notes_per_second: f64,
        /// How far the pitch moves to the notes, from 0 to 100.
        amount: f64,
        /// The glide time in milliseconds.
        glide_ms: f64,
        /// The seed of the notes.
        seed: u32,
    },
}

/// How one sentence differs from the voice recipe, from a tag such as
/// `[speed=1.15 gain=+3 attack=+30 eq4000=+4]`. The values are changes from the recipe: the speed
/// is a factor, and the others add to the recipe's own values.
#[derive(Debug, Clone, PartialEq)]
pub struct Direction {
    /// The speed factor: 1.2 is 20 % faster.
    pub speed: f64,
    /// The volume change in decibels.
    pub gain_db: f64,
    /// Semitones added to the pitch.
    pub pitch_semitones: f64,
    /// Semitones added to the throat size.
    pub formant_semitones: f64,
    /// Decibels added to each equaliser band.
    pub equaliser_db: [f64; 5],
    /// Added to the attack.
    pub attack: f64,
    /// Added to the sustain.
    pub sustain: f64,
    /// Added to the compression.
    pub compression: f64,
    /// The melody of the sentence.
    pub melody: MelodyDirection,
}

impl Default for Direction {
    fn default() -> Self {
        Self {
            speed: 1.0,
            gain_db: 0.0,
            pitch_semitones: 0.0,
            formant_semitones: 0.0,
            equaliser_db: [0.0; 5],
            attack: 0.0,
            sustain: 0.0,
            compression: 0.0,
            melody: MelodyDirection::Keep,
        }
    }
}

/// The names of the equaliser bands in a direction tag.
const BANDS: [&str; 5] = ["eq120", "eq500", "eq1500", "eq4000", "eq9000"];

fn scale(name: &str) -> Option<MusicalScale> {
    Some(match name {
        "pentatonic" => MusicalScale::Pentatonic,
        "major" => MusicalScale::Major,
        "minor" => MusicalScale::Minor,
        "blues" => MusicalScale::Blues,
        "chromatic" => MusicalScale::Chromatic,
        _ => return None,
    })
}

impl Direction {
    /// Reads the inside of a direction tag: `key=value` pairs split by spaces.
    ///
    /// The keys are `speed`, `gain`, `pitch`, `formant`, `eq120`, `eq500`, `eq1500`, `eq4000`,
    /// `eq9000`, `attack`, `sustain`, `compression` and `melody` (`notes` or `off`), with
    /// `scale`, `range`, `rate`, `amount`, `glide` and `seed` for notes.
    ///
    /// # Parameters
    ///
    /// - `inside`: the text between the brackets.
    ///
    /// # Returns
    ///
    /// The direction, or `None` when the text is not a direction (then it stays text).
    pub fn parse(inside: &str) -> Option<Self> {
        let mut direction = Self::default();
        let mut notes = false;
        let (mut scale_name, mut range, mut rate, mut amount, mut glide, mut seed) =
            (MusicalScale::Pentatonic, 12.0, 4.0, 100.0, 30.0, 1_u32);
        let mut any = false;
        for pair in inside.split_whitespace() {
            let (key, value) = pair.split_once('=')?;
            let number = || value.parse::<f64>().ok().filter(|n| n.is_finite());
            match key {
                "speed" => direction.speed = number().filter(|n| *n > 0.0)?,
                "gain" => direction.gain_db = number()?,
                "pitch" => direction.pitch_semitones = number()?,
                "formant" => direction.formant_semitones = number()?,
                "attack" => direction.attack = number()?,
                "sustain" => direction.sustain = number()?,
                "compression" => direction.compression = number()?,
                "melody" => match value {
                    "notes" => notes = true,
                    "off" => direction.melody = MelodyDirection::Off,
                    _ => return None,
                },
                "scale" => scale_name = scale(value)?,
                "range" => range = number()?,
                "rate" => rate = number()?,
                "amount" => amount = number()?,
                "glide" => glide = number()?,
                "seed" => seed = value.parse().ok()?,
                band => {
                    let index = BANDS.iter().position(|name| *name == band)?;
                    direction.equaliser_db[index] = number()?;
                }
            }
            any = true;
        }
        if notes {
            direction.melody = MelodyDirection::Notes {
                scale: scale_name,
                range_semitones: range,
                notes_per_second: rate,
                amount,
                glide_ms: glide,
                seed,
            };
        }
        any.then_some(direction)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_direction_tag() {
        let direction = Direction::parse("speed=1.2 gain=+3 eq4000=+4 attack=-30").unwrap();
        assert_eq!(direction.speed, 1.2);
        assert_eq!(direction.gain_db, 3.0);
        assert_eq!(direction.equaliser_db, [0.0, 0.0, 0.0, 4.0, 0.0]);
        assert_eq!(direction.attack, -30.0);
        assert_eq!(direction.melody, MelodyDirection::Keep);
    }

    #[test]
    fn reads_melody_notes_and_off() {
        let notes = Direction::parse("melody=notes scale=blues rate=3 seed=7").unwrap();
        assert!(matches!(
            notes.melody,
            MelodyDirection::Notes {
                scale: MusicalScale::Blues,
                notes_per_second: 3.0,
                seed: 7,
                ..
            }
        ));
        assert_eq!(
            Direction::parse("melody=off").unwrap().melody,
            MelodyDirection::Off
        );
    }

    #[test]
    fn leaves_other_brackets_as_text() {
        for inside in [
            "",
            "laughs",
            "speed=fast",
            "loud=3",
            "speed=0",
            "melody=maybe",
        ] {
            assert_eq!(Direction::parse(inside), None, "{inside}");
        }
    }
}
