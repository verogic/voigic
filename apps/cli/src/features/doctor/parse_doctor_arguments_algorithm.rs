use std::path::PathBuf;

use super::doctor_arguments_contract::DoctorArguments;

/// Reads the arguments that follow `voigic doctor`.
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
/// Returns a message when an argument is unknown or an option has no value.
pub fn parse_doctor_arguments(arguments: &[String]) -> Result<DoctorArguments, String> {
    let mut parsed = DoctorArguments::default();
    let mut rest = arguments.iter();
    while let Some(argument) = rest.next() {
        let mut value = || {
            rest.next()
                .cloned()
                .ok_or(format!("{argument} needs a value"))
        };
        match argument.as_str() {
            "--model" => parsed.model = Some(PathBuf::from(value()?)),
            "--onnxruntime" => parsed.onnx_runtime = Some(PathBuf::from(value()?)),
            "--espeak-ng" => parsed.espeak_ng = Some(PathBuf::from(value()?)),
            "--speak" => parsed.speak = true,
            "--json" => parsed.json = true,
            other => return Err(format!("unknown argument {other}")),
        }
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
    fn reads_the_options() {
        let parsed = parse_doctor_arguments(&args(&["--speak", "--json", "--model", "m"])).unwrap();
        assert!(parsed.speak && parsed.json);
        assert_eq!(parsed.model, Some(PathBuf::from("m")));
        assert_eq!(
            parse_doctor_arguments(&[]).unwrap(),
            DoctorArguments::default()
        );
    }

    #[test]
    fn refuses_unknown_arguments() {
        assert!(parse_doctor_arguments(&args(&["--loud"])).is_err());
        assert!(parse_doctor_arguments(&args(&["--model"])).is_err());
    }
}
