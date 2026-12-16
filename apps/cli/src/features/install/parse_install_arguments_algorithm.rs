use std::path::PathBuf;

use voigic_core::features::runtime_install::EXPERIMENTAL_RUNTIMES;

use super::install_arguments_contract::InstallArguments;

/// Reads the arguments that follow `voigic install`.
///
/// # Parameters
///
/// - `arguments`: the arguments after the command name.
/// - `known`: the runtimes that voigic can install.
///
/// # Returns
///
/// The parsed arguments, with `all` replaced by every known runtime.
///
/// # Errors
///
/// Returns a message when an option is unknown, a runtime is unknown, or no runtime is named.
pub fn parse_install_arguments(
    arguments: &[String],
    known: &[String],
) -> Result<InstallArguments, String> {
    let mut parsed = InstallArguments::default();
    let mut rest = arguments.iter();
    while let Some(argument) = rest.next() {
        match argument.as_str() {
            "--yes" | "-y" => parsed.yes = true,
            "--plan" => parsed.plan_only = true,
            "--json" => parsed.json = true,
            "--from" => {
                let folder = rest.next().ok_or("--from needs a folder")?;
                parsed.from = Some(PathBuf::from(folder));
            }
            option if option.starts_with('-') => return Err(format!("unknown option {option}")),
            // `all` leaves out the experimental runtimes: name them to install them.
            "all" => parsed.runtimes.extend(
                known
                    .iter()
                    .filter(|runtime| !EXPERIMENTAL_RUNTIMES.contains(&runtime.as_str()))
                    .cloned(),
            ),
            name if known.iter().any(|runtime| runtime == name) => {
                parsed.runtimes.push(name.to_string());
            }
            name => {
                return Err(format!(
                    "voigic cannot install {name:?}: choose from {} or all",
                    known.join(", ")
                ))
            }
        }
    }
    if parsed.runtimes.is_empty() {
        return Err(format!("name what to install: {} or all", known.join(", ")));
    }
    parsed.runtimes.dedup();
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn known() -> Vec<String> {
        args(&["espeak-ng", "kokoro", "onnxruntime"])
    }

    #[test]
    fn reads_runtimes_and_options() {
        let parsed =
            parse_install_arguments(&args(&["kokoro", "--yes", "--from", "d"]), &known()).unwrap();
        assert_eq!(parsed.runtimes, ["kokoro"]);
        assert!(parsed.yes);
        assert_eq!(parsed.from, Some(PathBuf::from("d")));
        let all = parse_install_arguments(&args(&["all", "--plan"]), &known()).unwrap();
        assert_eq!(all.runtimes, known());
        assert!(all.plan_only);
    }

    #[test]
    fn refuses_unknown_runtimes_and_nothing() {
        assert!(parse_install_arguments(&args(&["cobol"]), &known()).is_err());
        assert!(parse_install_arguments(&args(&["--yes"]), &known()).is_err());
        assert!(parse_install_arguments(&args(&["kokoro", "--loud"]), &known()).is_err());
    }
}
