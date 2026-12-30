//! Writes the TypeScript that the web app compiles against, so that a change here can't be missed
//! there.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use ts_rs::{Config, TS};

use super::reply::{
    About, AnswerKind, Blocker, Compared, ComparedChoice, ComparedOption, ComparedReturn,
    Description, Evaluated, Explained, ExplainedStep, FactDescription, Failed, Gap, GapEffect,
    ListDescription, Outcome, Problem, ResultDescription, Return, Source,
};
#[cfg(feature = "pdf")]
use super::reply::{Address, ByHand, Filing, FormStatus, Forms, Link, Step};
use super::{description, years};
use crate::rulebook;

/// Types for every reply, and for the name of every fact, list and code in any year.
pub fn typescript() -> Result<String, String> {
    let mut answers = BTreeSet::new();
    let mut results = BTreeSet::new();
    let mut lists = BTreeSet::new();
    let mut codes: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for year in years() {
        let year = description(&rulebook::for_year(year)?);
        lists.extend(year.lists.iter().map(|list| list.list));
        results.extend(year.results.iter().map(|result| result.fact));
        for fact in year.facts {
            answers.insert(fact.fact);
            if !fact.codes.is_empty() {
                codes.entry(fact.fact).or_default().extend(fact.codes);
            }
        }
    }

    let mut text = String::from(
        "// Generated from src/api by `cargo xtask engine`. Changes here are overwritten.\n",
    );
    union(&mut text, "AnswerFact", &answers);
    union(&mut text, "ResultFact", &results);
    union(&mut text, "ListName", &lists);
    text.push_str(
        "\n/** The codes that each fact can have, in any year. */\nexport type Codes = {\n",
    );
    for (fact, codes) in &codes {
        let codes: Vec<_> = codes.iter().map(|code| format!("\"{code}\"")).collect();
        // Writing to memory can't fail.
        let _ = writeln!(text, "  \"{fact}\": {};", codes.join(" | "));
    }
    text.push_str("};\n");

    let config = Config::default();
    for declaration in [
        AnswerKind::decl(&config),
        FactDescription::decl(&config),
        ListDescription::decl(&config),
        ResultDescription::decl(&config),
        Return::decl(&config),
        Description::decl(&config),
        Problem::decl(&config),
        Failed::decl(&config),
        About::decl(&config),
        GapEffect::decl(&config),
        Gap::decl(&config),
        Blocker::decl(&config),
        Outcome::decl(&config),
        Evaluated::decl(&config),
        ComparedReturn::decl(&config),
        ComparedOption::decl(&config),
        ComparedChoice::decl(&config),
        Compared::decl(&config),
        Source::decl(&config),
        ExplainedStep::decl(&config),
        Explained::decl(&config),
    ] {
        let _ = writeln!(text, "\nexport {declaration}");
    }
    #[cfg(feature = "pdf")]
    for declaration in [
        ByHand::decl(&config),
        Link::decl(&config),
        Step::decl(&config),
        Address::decl(&config),
        Filing::decl(&config),
        FormStatus::decl(&config),
        Forms::decl(&config),
    ] {
        let _ = writeln!(text, "\nexport {declaration}");
    }
    Ok(text)
}

fn union(text: &mut String, name: &str, members: &BTreeSet<&str>) {
    let _ = write!(text, "\nexport type {name} =");
    for member in members {
        let _ = write!(text, "\n  | \"{member}\"");
    }
    text.push_str(";\n");
}
