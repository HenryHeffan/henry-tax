//! Repository tasks. `cargo xtask check` runs everything GitHub requires.

mod boundaries;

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

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args != ["check"] {
        eprintln!("usage: cargo xtask check");
        return ExitCode::from(2);
    }

    let mut failed = failures(CHECKS, run_cargo);
    println!("\n== namespaces");
    let problems = boundaries::check(&Path::new(ROOT).join("src"));
    for problem in &problems {
        eprintln!("{problem}");
    }
    if !problems.is_empty() {
        failed.push("namespaces");
    }
    if failed.is_empty() {
        println!("\nAll {} checks passed.", CHECKS.len() + 1);
        ExitCode::SUCCESS
    } else {
        eprintln!("\nFailed: {}", failed.join("; "));
        ExitCode::FAILURE
    }
}

/// Runs every check, even after one fails, and returns the names of those that failed.
fn failures<'a>(
    checks: &[(&'a str, &[&str])],
    mut run: impl FnMut(&[&str]) -> bool,
) -> Vec<&'a str> {
    let mut failed = Vec::new();
    for (name, args) in checks {
        println!("\n== {name}: cargo {}", args.join(" "));
        if !run(args) {
            failed.push(*name);
        }
    }
    failed
}

fn run_cargo(args: &[&str]) -> bool {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    // From the workspace root, so that running this in a crate's folder still checks everything.
    match Command::new(cargo).args(args).current_dir(ROOT).status() {
        Ok(status) => status.success(),
        Err(error) => {
            eprintln!("could not start cargo: {error}");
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
