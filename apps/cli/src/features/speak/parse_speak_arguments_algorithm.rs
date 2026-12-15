use std::path::PathBuf;

use super::speak_arguments_contract::SpeakArguments;

/// The WAV file that `voigic speak` writes when `--out` is not given.
const DEFAULT_OUT: &str = "speech.wav";

/// Reads the arguments that follow `voigic speak`.
///
/// # Parameters
///
/// - `arguments`: the arguments after the command name.
///
/// # Returns
///
/// The parsed arguments.
///
/// # Errors
///
/// Returns a message when an option is unknown or has no value, the recipe is missing, or the
/// text and `--jobs` are both missing or both given.
pub fn parse_speak_arguments(arguments: &[String]) -> Result<SpeakArguments, String> {
    let mut parsed = SpeakArguments {
        out: PathBuf::from(DEFAULT_OUT),
        ..SpeakArguments::default()
    };
    let mut recipe = None;
    let mut text = None;
    let mut rest = arguments.iter();
    while let Some(argument) = rest.next() {
        let mut value = || {
            rest.next()
                .cloned()
                .ok_or(format!("{argument} needs a value"))
        };
        match argument.as_str() {
            "--recipe" => recipe = Some(PathBuf::from(value()?)),
            "--out" => parsed.out = PathBuf::from(value()?),
            "--model" => parsed.model = Some(PathBuf::from(value()?)),
            "--onnxruntime" => parsed.onnx_runtime = Some(PathBuf::from(value()?)),
            "--espeak-ng" => parsed.espeak_ng = Some(PathBuf::from(value()?)),
            "--jobs" => parsed.jobs = Some(value()?),
            "--json" => parsed.json = true,
            option if option.starts_with("--") => return Err(format!("unknown option {option}")),
            _ if text.is_some() => return Err("give the text as one argument, in quotes".into()),
            _ => text = Some(argument.clone()),
        }
    }
    parsed.recipe = recipe.ok_or("--recipe is missing")?;
    match (&parsed.jobs, text) {
        (Some(_), Some(_)) => return Err("give the text or --jobs, not both".into()),
        (Some(_), None) => {}
        (None, text) => parsed.text = text.ok_or("the text is missing")?,
    }
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn reads_the_command_of_the_plan() {
        let parsed = parse_speak_arguments(&args(&["--recipe", "r.json", "Hello."])).unwrap();
        assert_eq!(parsed.recipe, PathBuf::from("r.json"));
        assert_eq!(parsed.text, "Hello.");
        assert_eq!(parsed.out, PathBuf::from("speech.wav"));
        assert!(!parsed.json);
    }

    #[test]
    fn reads_a_jobs_batch_in_place_of_the_text() {
        let parsed = parse_speak_arguments(&args(&["--recipe", "r.json", "--jobs", "-"])).unwrap();
        assert_eq!(parsed.jobs.as_deref(), Some("-"));
        assert!(
            parse_speak_arguments(&args(&["--recipe", "r.json", "--jobs", "-", "Hi."])).is_err()
        );
    }

    #[test]
    fn refuses_missing_parts() {
        assert!(parse_speak_arguments(&args(&["Hello."])).is_err());
        assert!(parse_speak_arguments(&args(&["--recipe", "r.json"])).is_err());
        assert!(parse_speak_arguments(&args(&["--recipe"])).is_err());
        assert!(parse_speak_arguments(&args(&["--recipe", "r.json", "--loud", "x"])).is_err());
    }
}
