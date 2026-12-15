use std::io::{BufRead, IsTerminal, Write};
use std::process::ExitCode;

use serde_json::json;
use voigic_core::features::runtime_install::{
    home_folder, install_runtime, installable_runtimes, plan_install, this_platform, Consent,
    InstallPlan, InstallProgress, InstallSource,
};

use super::install_arguments_contract::InstallArguments;
use super::parse_install_arguments_algorithm::parse_install_arguments;

/// Runs `voigic install`: shows each plan, asks for consent unless `--yes` was given, and
/// installs.
///
/// # Parameters
///
/// - `arguments`: the arguments after `install`.
///
/// # Returns
///
/// 0 when everything is installed, 1 when an installation fails, 2 when the arguments are
/// wrong, 3 when the user did not agree.
pub fn run(arguments: &[String]) -> ExitCode {
    let parsed = match parse_install_arguments(arguments, &installable_runtimes()) {
        Ok(parsed) => parsed,
        Err(message) => {
            eprintln!("voigic install: {message}");
            return ExitCode::from(2);
        }
    };
    let Some(home) = home_folder() else {
        eprintln!("voigic install: no home folder (USERPROFILE or HOME)");
        return ExitCode::FAILURE;
    };
    let mut plans = Vec::new();
    for runtime in &parsed.runtimes {
        match plan_install(runtime, &this_platform(), &home) {
            Ok(plan) => plans.push(plan),
            Err(error) => {
                report_error(&parsed, runtime, &error.to_string());
                return ExitCode::FAILURE;
            }
        }
    }
    for plan in &plans {
        show_plan(&parsed, plan);
    }
    if parsed.plan_only {
        return ExitCode::SUCCESS;
    }
    if !parsed.yes && !ask_consent(&parsed) {
        if parsed.json {
            println!("{}", json!({ "event": "declined" }));
        } else {
            eprintln!("Nothing was installed. Run again with --yes to agree.");
        }
        return ExitCode::from(3);
    }
    let consent = Consent {
        agreed: true,
        accepted_licence: None,
    };
    let source = parsed
        .from
        .clone()
        .map_or(InstallSource::Download, InstallSource::LocalFolder);
    for plan in &plans {
        let result = install_runtime(plan, &consent, &source, &|progress| {
            show_progress(&parsed, plan, progress);
            true
        });
        match result {
            Ok(program) => {
                if parsed.json {
                    println!(
                        "{}",
                        json!({ "event": "installed", "runtime": plan.runtime, "program": program })
                    );
                } else {
                    eprintln!();
                    println!(
                        "installed {} {} in {}",
                        plan.title,
                        plan.version,
                        plan.folder.display()
                    );
                }
            }
            Err(error) => {
                if !parsed.json {
                    eprintln!();
                }
                report_error(&parsed, &plan.runtime, &error.to_string());
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}

fn show_plan(parsed: &InstallArguments, plan: &InstallPlan) {
    if parsed.json {
        let mut value = plan.to_value();
        value["event"] = json!("plan");
        println!("{value}");
        return;
    }
    println!("{} {}", plan.title, plan.version);
    println!("  licence  {} ({})", plan.licence.id, plan.licence.url);
    println!("  source   {}", plan.source);
    for file in &plan.files {
        println!(
            "  file     {} ({})",
            file.name(),
            megabytes(file.size_bytes)
        );
        println!("           sha256 {}", file.sha256);
    }
    println!("  folder   {}", plan.folder.display());
    for command in &plan.other_commands {
        println!("  or run   {command}");
    }
}

fn ask_consent(parsed: &InstallArguments) -> bool {
    if parsed.json || !std::io::stdin().is_terminal() {
        return false;
    }
    let what = if parsed.from.is_some() {
        "Copy and check these files"
    } else {
        "Download and install these files"
    };
    print!("{what}? [y/N] ");
    let _ = std::io::stdout().flush();
    let mut answer = String::new();
    let _ = std::io::stdin().lock().read_line(&mut answer);
    matches!(answer.trim(), "y" | "Y" | "yes" | "Yes")
}

fn show_progress(parsed: &InstallArguments, plan: &InstallPlan, progress: &InstallProgress) {
    if parsed.json {
        let mut value = progress.to_value();
        value["event"] = json!("progress");
        value["runtime"] = json!(plan.runtime);
        println!("{value}");
    } else {
        let percent = (progress.done_bytes * 100)
            .checked_div(progress.total_bytes)
            .unwrap_or(0);
        eprint!(
            "\r  {:<11} {} ({}/{}) {:>3} %   ",
            progress.step.name(),
            progress.file,
            progress.file_number,
            progress.file_count,
            percent.min(100)
        );
    }
}

fn report_error(parsed: &InstallArguments, runtime: &str, message: &str) {
    if parsed.json {
        println!(
            "{}",
            json!({ "event": "failed", "runtime": runtime, "message": message })
        );
    } else {
        eprintln!("voigic install: {message}");
    }
}

fn megabytes(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_000_000.0)
}
