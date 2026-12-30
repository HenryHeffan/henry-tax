//! Checks which namespaces of the library use which.
//!
//! A namespace is a top-level module in `src/`. It may name another only as `crate::<name>`,
//! and only if `ALLOWED` lists it. Anything harder to check, such as `crate::{us, ma}` or
//! `super::super::`, is rejected so that nothing slips past.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const ALLOWED: &[(&str, &[&str])] = &[
    ("engine", &[]),
    ("facts", &["engine"]),
    // Rules may use `scenario`, which only exists while testing.
    // Federal rules never read a state.
    ("us", &["engine", "facts", "scenario"]),
    // State rules may read federal facts, but not another state's.
    ("ga", &["engine", "facts", "scenario", "us"]),
    ("ma", &["engine", "facts", "scenario", "us"]),
    ("ny", &["engine", "facts", "scenario", "us"]),
    ("save", &["engine"]),
    ("rulebook", &["engine", "facts", "us", "ga", "ma", "ny"]),
    // The public interface. It turns the rest into JSON, and has no tax logic.
    ("api", &["engine", "rulebook", "save", "forms", "optimizer"]),
    ("optimizer", &["engine", "facts"]),
    ("forms", &["engine", "facts"]),
    // For developing this repository, and never part of a release.
    ("cases", &["engine", "save", "rulebook"]),
    ("scenario", &["engine", "rulebook"]),
    ("lint", &["cases", "engine", "facts", "rulebook", "forms"]),
];

/// Every problem in the library's `src` folder. `lib.rs` only declares the namespaces, so it is
/// not checked.
pub fn check(src: &Path) -> Vec<String> {
    let mut files = Vec::new();
    if let Err(error) = rust_files(src, &mut files) {
        return vec![format!("could not read {}: {error}", src.display())];
    }
    files.sort();

    let mut problems = Vec::new();
    for file in files {
        let inside = file.strip_prefix(src).unwrap_or(&file);
        if inside == Path::new("lib.rs") {
            continue;
        }
        match fs::read_to_string(&file) {
            Ok(text) => problems.extend(check_file(inside, &text)),
            Err(error) => problems.push(format!("could not read {}: {error}", file.display())),
        }
    }
    problems
}

fn rust_files(folder: &Path, found: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            rust_files(&path, found)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
    Ok(())
}

/// `file` is relative to `src`, such as `us/child_credit.rs`.
fn check_file(file: &Path, text: &str) -> Vec<String> {
    let first = file.iter().next().unwrap_or_default().to_string_lossy();
    let own = first.trim_end_matches(".rs");
    let Some((_, allowed)) = ALLOWED.iter().find(|(name, _)| *name == own) else {
        return vec![format!(
            "src/{}: `{own}` is not a namespace listed in xtask/src/boundaries.rs",
            file.display()
        )];
    };
    // Here `super::` can be the crate root, so `super::ma` would reach another namespace.
    let is_namespace_root = file.iter().count() == 1 || file == Path::new(own).join("mod.rs");

    let mut problems = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let code = line.split("//").next().unwrap_or_default();
        let mut report = |what: String| {
            problems.push(format!("src/{}:{}: {what}", file.display(), index + 1));
        };

        for used in names_after(code, "crate::") {
            if used.is_empty() {
                report("name one namespace after `crate::`, without braces or `*`".into());
            } else if used != own && !allowed.contains(&used) {
                report(format!("`{own}` may not use `{used}`"));
            }
        }
        if code.contains("super::super::") || code.contains("crate as ") {
            report("write the path as `crate::<namespace>`".into());
        }
        if is_namespace_root {
            for used in names_after(code, "super::") {
                if used != own && ALLOWED.iter().any(|(name, _)| *name == used) {
                    report(format!("write `super::{used}` as `crate::{used}`"));
                }
            }
            if code.contains("super::{") {
                report("write the path as `crate::<namespace>`".into());
            }
        }
    }
    problems
}

/// The identifier after each `prefix`, or an empty string where something else follows it.
fn names_after<'a>(code: &'a str, prefix: &'a str) -> impl Iterator<Item = &'a str> {
    code.split(prefix).skip(1).map(|rest| {
        let end = rest.find(|c: char| !c.is_alphanumeric() && c != '_');
        &rest[..end.unwrap_or(rest.len())]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(file: &str, text: &str) -> usize {
        check_file(Path::new(file), text).len()
    }

    #[test]
    fn allowed_uses_pass() {
        assert_eq!(problems("ma/income.rs", "use crate::us::Agi;"), 0);
        assert_eq!(problems("us/credits/child.rs", "use super::shared;"), 0);
        assert_eq!(problems("us/mod.rs", "use crate::us::income;"), 0);
        assert_eq!(problems("us/mod.rs", "mod tests { use super::*; }"), 0);
        assert_eq!(problems("us/mod.rs", "// unlike crate::ma::Agi"), 0);
    }

    #[test]
    fn forbidden_uses_fail() {
        assert_eq!(problems("us/income.rs", "use crate::ma::Income;"), 1);
        assert_eq!(problems("ny/mod.rs", "let x = crate::ma::rate();"), 1);
        assert_eq!(problems("us/mod.rs", "use crate::optimizer::Best;"), 1);
        assert_eq!(problems("forms/mod.rs", "use crate::us::Agi;"), 1);
    }

    #[test]
    fn ways_around_the_check_fail() {
        assert_eq!(problems("us/income.rs", "use crate::{engine, ma};"), 1);
        assert_eq!(problems("us/income.rs", "use crate::*;"), 1);
        assert_eq!(problems("us/income.rs", "use crate as c;"), 1);
        assert_eq!(problems("us/income.rs", "use super::super::ma;"), 1);
        assert_eq!(problems("us/mod.rs", "use super::ma::Income;"), 1);
        assert_eq!(problems("us/mod.rs", "use super::{ma, ny};"), 1);
        // A name exported by lib.rs, which could come from anywhere.
        assert_eq!(problems("us/income.rs", "use crate::Agi;"), 1);
    }

    #[test]
    fn a_new_namespace_must_be_listed() {
        assert_eq!(problems("nj/mod.rs", ""), 1);
        assert_eq!(problems("nj.rs", ""), 1);
    }

    #[test]
    fn the_library_is_found_and_a_missing_folder_is_a_problem() {
        let src = Path::new(crate::ROOT).join("src");
        let mut files = Vec::new();
        rust_files(&src, &mut files).unwrap();
        assert!(files.len() > ALLOWED.len());
        assert_eq!(check(&src.join("missing")).len(), 1);
    }
}
