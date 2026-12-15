use std::path::PathBuf;

/// One sentence of a `--jobs` batch: the text, the WAV file and, if given, the speed.
#[derive(Debug, Clone, PartialEq)]
pub struct SpeakJob {
    /// The text to say.
    pub text: String,
    /// The WAV file to write.
    pub file: PathBuf,
    /// The speed for this sentence, in place of the recipe's.
    pub speed: Option<f64>,
}

/// Reads a `--jobs` batch: a JSON list of `{ "text", "file", "speed" }`, the same list that the
/// website's `speak-kokoro.py` reads.
///
/// # Parameters
///
/// - `json`: the JSON text.
///
/// # Returns
///
/// The jobs, in order.
///
/// # Errors
///
/// Returns a message when the JSON is not a list, a job has no text or no file, or a speed is
/// not a number from 0.5 to 2.
pub fn speak_jobs(json: &str) -> Result<Vec<SpeakJob>, String> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("the jobs are not JSON: {e}"))?;
    let list = value
        .as_array()
        .ok_or("the jobs must be a JSON list of { text, file, speed }")?;
    list.iter()
        .enumerate()
        .map(|(index, job)| {
            let number = index + 1;
            let text = job["text"]
                .as_str()
                .filter(|text| !text.trim().is_empty())
                .ok_or(format!("job {number} has no text"))?;
            let file = job["file"]
                .as_str()
                .filter(|file| !file.is_empty())
                .ok_or(format!("job {number} has no file"))?;
            let speed = match &job["speed"] {
                serde_json::Value::Null => None,
                speed => Some(
                    speed
                        .as_f64()
                        .filter(|speed| (0.5..=2.0).contains(speed))
                        .ok_or(format!("job {number}: the speed must be from 0.5 to 2"))?,
                ),
            };
            Ok(SpeakJob {
                text: text.to_owned(),
                file: PathBuf::from(file),
                speed,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_website_batch() {
        let jobs = speak_jobs(
            r#"[{"text":"One.","file":"a.wav","speed":0.95},{"text":"Two.","file":"b.wav"}]"#,
        )
        .unwrap();
        assert_eq!(jobs[0].speed, Some(0.95));
        assert_eq!(jobs[1].file, PathBuf::from("b.wav"));
        assert_eq!(jobs[1].speed, None);
    }

    #[test]
    fn refuses_bad_jobs() {
        assert!(speak_jobs("{}").is_err());
        assert!(speak_jobs(r#"[{"text":" ","file":"a.wav"}]"#).is_err());
        assert!(speak_jobs(r#"[{"text":"x"}]"#).is_err());
        assert!(speak_jobs(r#"[{"text":"x","file":"a.wav","speed":3}]"#).is_err());
    }
}
