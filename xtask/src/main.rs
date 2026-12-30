//! Repository tasks. `cargo xtask check` runs everything GitHub requires, and
//! `cargo xtask engine` builds the engine for the web app. `cargo xtask namespaces` is the one check
//! that isn't a command of its own, for running the checks side by side.

mod boundaries;
mod engine;

use std::path::Path;
use std::process::{Command, ExitCode};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

/// The required checks that are cargo commands. `main` adds the namespace check.
const CHECKS: &[(&str, &[&str])] = &[
    ("formatting", &["fmt", "--all", "--check"]),
    (
        "clippy",
        &[
            "clippy",
            "--locked",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--",
            "-D",
            "warnings",
        ],
    ),
    (
        "native build",
        &["build", "--locked", "--workspace", "--all-features"],
    ),
    // Everything the browser runs, and nothing that only runs on a developer's machine.
    (
        "WebAssembly build",
        &[
            "build",
            "--locked",
            "--workspace",
            "--exclude=henry-tax-cli",
            "--exclude=xtask",
            "--all-features",
            "--target=wasm32-unknown-unknown",
        ],
    ),
    (
        "tests",
        &[
            "nextest",
            "run",
            "--locked",
            "--workspace",
            "--all-features",
        ],
    ),
    // nextest doesn't run examples in documentation.
    (
        "documentation tests",
        &["test", "--locked", "--workspace", "--all-features", "--doc"],
    ),
    (
        "test cases",
        &[
            "run",
            "--locked",
            "--quiet",
            "-p",
            "henry-tax-cli",
            "--",
            "cases",
        ],
    ),
    (
        "rules",
        &[
            "run",
            "--locked",
            "--quiet",
            "-p",
            "henry-tax-cli",
            "--",
            "lint",
        ],
    ),
    ("licenses and advisories", &["deny", "--locked", "check"]),
];

/// The web app's checks, which are npm commands. They need the engine to be built first.
const WEB_CHECKS: &[(&str, &[&str])] = &[
    ("web app packages", &["ci", "--no-audit", "--no-fund"]),
    ("web app types, tests and build", &["run", "check"]),
    ("web app in a browser", &["run", "browser"]),
];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["check"] => check(),
        ["namespaces"] if namespaces() => ExitCode::SUCCESS,
        ["namespaces"] => ExitCode::FAILURE,
        ["engine"] => match engine::build() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("usage: cargo xtask <check, namespaces or engine>");
            ExitCode::from(2)
        }
    }
}

fn check() -> ExitCode {
    let mut failed = failures(CHECKS, run_cargo);
    println!("\n== namespaces");
    if !namespaces() {
        failed.push("namespaces");
    }
    println!("\n== web app engine");
    if let Err(error) = engine::build() {
        eprintln!("{error}");
        failed.push("web app engine");
    }
    failed.extend(failures(WEB_CHECKS, run_npm));
    if failed.is_empty() {
        let count = CHECKS.len() + WEB_CHECKS.len() + 2;
        println!("\nAll {count} checks passed.");
        ExitCode::SUCCESS
    } else {
        eprintln!("\nFailed: {}", failed.join("; "));
        ExitCode::FAILURE
    }
}

/// Whether each namespace only uses those that it may.
fn namespaces() -> bool {
    let problems = boundaries::check(&Path::new(ROOT).join("src"));
    for problem in &problems {
        eprintln!("{problem}");
    }
    problems.is_empty()
}

/// Runs every check, even after one fails, and returns the names of those that failed.
fn failures<'a>(
    checks: &[(&'a str, &[&str])],
    mut run: impl FnMut(&[&str]) -> bool,
) -> Vec<&'a str> {
    let mut failed = Vec::new();
    for (name, args) in checks {
        println!("\n== {name}: {}", args.join(" "));
        if !run(args) {
            failed.push(*name);
        }
    }
    failed
}

fn run_cargo(args: &[&str]) -> bool {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    // From the workspace root, so that running this in a crate's folder still checks everything.
    succeeds(Command::new(cargo).args(args).current_dir(ROOT))
}

fn run_npm(args: &[&str]) -> bool {
    let folder = Path::new(ROOT).join("ui");
    succeeds(Command::new("npm").args(args).current_dir(folder))
}

fn succeeds(command: &mut Command) -> bool {
    match command.status() {
        Ok(status) => status.success(),
        Err(error) => {
            let name = command.get_program().to_string_lossy();
            eprintln!("could not start {name}: {error}");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_check_runs_and_only_failures_are_reported() {
        let checks: &[(&str, &[&str])] = &[("a", &["1"]), ("b", &["2"]), ("c", &["3"])];
        let mut ran = Vec::new();
        let failed = failures(checks, |args| {
            ran.push(args.join(" "));
            args == ["3"]
        });
        assert_eq!(ran, ["1", "2", "3"]);
        assert_eq!(failed, ["a", "b"]);
    }

    #[test]
    fn a_failing_command_is_a_failure() {
        assert!(!run_cargo(&["no-such-cargo-command"]));
    }
}
