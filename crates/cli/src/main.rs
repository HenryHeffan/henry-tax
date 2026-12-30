//! Developer command line tool. For development and testing only.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use henry_tax::{api, cases, lint};

const USAGE: &str = "usage:
  henry-tax-cli cases [file or folder]...  run test cases, from cases/ if none are named
  henry-tax-cli compare <year> <file>      list what differs if a case were for another year
  henry-tax-cli schema <year>              print the JSON Schema for a saved return
  henry-tax-cli lint                       check the rules for every year
  henry-tax-cli types                      print the TypeScript types for the web app";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["cases"] => {
            let folder = Path::new("cases");
            if folder.exists() {
                run_cases(&[folder.into()])
            } else {
                println!("There is no cases folder yet, so no cases ran.");
                ExitCode::SUCCESS
            }
        }
        ["cases", paths @ ..] => run_cases(&paths.iter().map(PathBuf::from).collect::<Vec<_>>()),
        ["compare", year, file] => match (year.parse(), fs::read_to_string(file)) {
            (Ok(year), Ok(text)) => match cases::compare(&text, year) {
                Ok(lines) if lines.is_empty() => finish(&["nothing differs".into()]),
                Ok(lines) => finish(&lines),
                Err(problems) => fail(&problems),
            },
            (Err(_), _) => fail(&[format!("`{year}` isn't a year")]),
            (_, Err(error)) => fail(&[format!("{file}: {error}")]),
        },
        ["schema", year] => match year.parse().map(cases::schema) {
            Ok(Ok(schema)) => finish(&[schema.trim_end().to_owned()]),
            Ok(Err(problem)) => fail(&[problem]),
            Err(_) => fail(&[format!("`{year}` isn't a year")]),
        },
        ["types"] => match api::typescript() {
            Ok(types) => finish(&[types.trim_end().to_owned()]),
            Err(problem) => fail(&[problem]),
        },
        ["lint"] => run_lint(),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn run_lint() -> ExitCode {
    // Without the folder, no rule has a case yet, and the linter says so for each rule.
    let folder = Path::new("cases");
    let mut files = Vec::new();
    let found = if folder.exists() {
        json_files(folder, &mut files)
    } else {
        Ok(())
    };
    let texts = found.and_then(|()| files.iter().map(fs::read_to_string).collect());
    let texts: Vec<String> = match texts {
        Ok(texts) => texts,
        Err(error) => return fail(&[format!("cases: {error}")]),
    };
    for (check, arrives) in lint::NOT_CHECKED_YET {
        println!("Not checked until {arrives}: {check}");
    }
    let problems = lint::run(&texts);
    if problems.is_empty() {
        finish(&["No problems found.".into()])
    } else {
        fail(&problems.iter().map(ToString::to_string).collect::<Vec<_>>())
    }
}

fn finish(lines: &[String]) -> ExitCode {
    lines.iter().for_each(|line| println!("{line}"));
    ExitCode::SUCCESS
}

fn fail(problems: &[String]) -> ExitCode {
    problems.iter().for_each(|problem| eprintln!("{problem}"));
    ExitCode::FAILURE
}

fn run_cases(paths: &[PathBuf]) -> ExitCode {
    let mut files = Vec::new();
    for path in paths {
        if let Err(error) = json_files(path, &mut files) {
            return fail(&[format!("{}: {error}", path.display())]);
        }
    }
    files.sort();
    files.dedup();
    if files.is_empty() {
        return fail(&["there are no .json files there".into()]);
    }

    let (mut passed, mut waiting, mut failed) = (0, 0, 0);
    for file in &files {
        let mut report = match fs::read_to_string(file) {
            Ok(text) => cases::run(&text),
            Err(error) => cases::Report {
                broken: vec![error.to_string()],
                ..cases::Report::default()
            },
        };
        if file
            .file_stem()
            .is_none_or(|name| name != report.id.as_str())
        {
            let what = "the file name must be the case's `id`, so that no two cases share one";
            report.broken.push(what.into());
        }
        let outcome = if report.blocks() {
            failed += 1;
            "FAILED"
        } else if !report.failures.is_empty() {
            waiting += 1;
            "pending"
        } else {
            passed += 1;
            if report.pending {
                "passes, so `pending` can be removed"
            } else {
                continue;
            }
        };
        println!("{}: {outcome}", file.display());
        for problem in report.broken.iter().chain(&report.failures) {
            println!("  {problem}");
        }
    }
    println!("{passed} passed, {waiting} pending, {failed} failed");
    if failed > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// A file, or every .json file in a folder and the folders inside it.
fn json_files(path: &Path, found: &mut Vec<PathBuf>) -> io::Result<()> {
    if !fs::metadata(path)?.is_dir() {
        found.push(path.into());
        return Ok(());
    }
    for entry in fs::read_dir(path)? {
        let path = entry?.path();
        if path.is_dir() || path.extension().is_some_and(|kind| kind == "json") {
            json_files(&path, found)?;
        }
    }
    Ok(())
}
