//! Developer command line tool. For development and testing only.

use std::process::ExitCode;

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        // Fails on purpose: a linter that checks nothing must not look like a pass.
        Some("lint") => eprintln!("henry-tax lint is not built yet. It arrives with task F5."),
        _ => eprintln!("usage: henry-tax lint"),
    }
    ExitCode::from(2)
}
