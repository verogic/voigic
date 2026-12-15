use std::path::PathBuf;

use super::narrate_arguments_contract::NarrateArguments;

/// Reads the arguments that follow `voigic narrate`.
///
/// # Parameters
///
/// - `arguments`: the arguments after the command name.
///
/// # Returns
///
/// The parsed arguments. Without `--out`, the files go beside the script, with its name.
///
/// # Errors
///
/// Returns a message when an option is unknown or has no value, or the recipe or the script is
/// missing.
pub fn parse_narrate_arguments(arguments: &[String]) -> Result<NarrateArguments, String> {
    let mut parsed = NarrateArguments::default();
    let mut recipe = None;
    let mut script = None;
    let mut out = None;
    let mut rest = arguments.iter();
    while let Some(argument) = rest.next() {
        let mut value = || {
            rest.next()
                .cloned()
                .ok_or(format!("{argument} needs a value"))
        };
        match argument.as_str() {
            "--recipe" => recipe = Some(PathBuf::from(value()?)),
            "--script" => script = Some(PathBuf::from(value()?)),
            "--out" => out = Some(PathBuf::from(value()?)),
            "--pronunciations" => parsed.pronunciations = Some(PathBuf::from(value()?)),
            "--mp3" => parsed.mp3 = true,
            "--ffmpeg" => parsed.ffmpeg = Some(PathBuf::from(value()?)),
            "--model" => parsed.model = Some(PathBuf::from(value()?)),
            "--onnxruntime" => parsed.onnx_runtime = Some(PathBuf::from(value()?)),
            "--espeak-ng" => parsed.espeak_ng = Some(PathBuf::from(value()?)),
            "--json" => parsed.json = true,
            option => return Err(format!("unknown argument {option}")),
        }
    }
    parsed.recipe = recipe.ok_or("--recipe is missing")?;
    parsed.script = script.ok_or("--script is missing")?;
    parsed.out = out.unwrap_or_else(|| parsed.script.with_extension(""));
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn writes_beside_the_script_by_default() {
        let parsed =
            parse_narrate_arguments(&args(&["--recipe", "r.json", "--script", "v/intro.md"]))
                .unwrap();
        assert_eq!(parsed.out, PathBuf::from("v/intro"));
        assert!(!parsed.mp3);
    }

    #[test]
    fn reads_every_option() {
        let parsed = parse_narrate_arguments(&args(&[
            "--recipe",
            "r.json",
            "--script",
            "s.txt",
            "--out",
            "out/take",
            "--pronunciations",
            "p.json",
            "--mp3",
            "--json",
        ]))
        .unwrap();
        assert_eq!(parsed.out, PathBuf::from("out/take"));
        assert_eq!(parsed.pronunciations, Some(PathBuf::from("p.json")));
        assert!(parsed.mp3 && parsed.json);
    }

    #[test]
    fn refuses_missing_parts() {
        assert!(parse_narrate_arguments(&args(&["--script", "s.txt"])).is_err());
        assert!(parse_narrate_arguments(&args(&["--recipe", "r.json"])).is_err());
        assert!(parse_narrate_arguments(&args(&["--recipe", "r.json", "s.txt"])).is_err());
    }
}
