use std::process::ExitCode;

use serde_json::json;
use voigic_core::features::doctor::{device_check, locate_runtimes, RuntimeOverrides};
use voigic_core::features::runtime_install::home_folder;

use super::doctor_arguments_contract::DoctorArguments;
use super::parse_doctor_arguments_algorithm::parse_doctor_arguments;

/// Runs `voigic doctor`: reports each runtime and, with `--speak`, runs the device check.
///
/// # Parameters
///
/// - `arguments`: the arguments after `doctor`.
///
/// # Returns
///
/// 0 when everything is there (and the check passed), 1 when not, 2 when the arguments are
/// wrong.
pub fn run(arguments: &[String]) -> ExitCode {
    let parsed = match parse_doctor_arguments(arguments) {
        Ok(parsed) => parsed,
        Err(message) => {
            eprintln!("voigic doctor: {message}");
            return ExitCode::from(2);
        }
    };
    let located = locate_runtimes(home_folder().as_deref(), &overrides(&parsed));
    let check = (parsed.speak && located.report.ready()).then(|| device_check(&located));
    let ok = located.report.ready()
        && check
            .as_ref()
            .is_none_or(|result| result.as_ref().is_ok_and(|check| check.passed()));
    if parsed.json {
        let mut value = located.report.to_value();
        if let Some(result) = &check {
            value["deviceCheck"] = match result {
                Ok(check) => check.to_value(),
                Err(error) => json!({ "passed": false, "message": error.to_string() }),
            };
        }
        value["ok"] = json!(ok);
        println!("{value}");
    } else {
        for status in &located.report.runtimes {
            match &status.path {
                Some(path) => println!(
                    "found    {:<12} {} ({}{})",
                    status.runtime,
                    path.display(),
                    status.origin.map_or("", |origin| origin.name()),
                    status
                        .version
                        .as_ref()
                        .map_or(String::new(), |version| format!(", {version}")),
                ),
                None => println!(
                    "missing  {:<12} install with: voigic install {} --yes",
                    status.runtime, status.runtime
                ),
            }
        }
        match &check {
            Some(Ok(check)) if check.passed() => println!(
                "check    passed: \"{}\" gave {:.2} s of audio, peak {:.2}, in {} ms",
                check.sentence, check.seconds, check.peak, check.first_sound_ms
            ),
            Some(Ok(check)) => println!(
                "check    failed: the audio is silent. {}",
                check.advice().unwrap_or_default()
            ),
            Some(Err(error)) => println!("check    failed: {error}"),
            None if parsed.speak => println!("check    skipped: install what is missing first"),
            None => {}
        }
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn overrides(parsed: &DoctorArguments) -> RuntimeOverrides {
    RuntimeOverrides {
        model_folder: parsed.model.clone(),
        onnx_runtime: parsed.onnx_runtime.clone(),
        espeak_ng: parsed.espeak_ng.clone(),
    }
}
