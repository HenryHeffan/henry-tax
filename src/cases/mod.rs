//! Test cases: a saved return with the answers someone worked out from the official sources.
//!
//! Only for developing this repository.

use std::collections::{BTreeMap, BTreeSet};

use crate::engine::{Answers, Blocked, EntityId, Eval, Evaluation, FactRef, Ruleset, Value};
use crate::rulebook;
use crate::save::{self, Json, Problem, Reader, Table, write_value};

/// What happened when a case ran.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub id: String,
    /// The rules for it aren't finished, so it is allowed to fail.
    pub pending: bool,
    /// Mistakes in how the case is written, which matter even while it is pending.
    pub broken: Vec<String>,
    /// Where the case and the rules disagree.
    pub failures: Vec<String>,
}

impl Report {
    /// Whether this should stop a change from being merged.
    pub fn blocks(&self) -> bool {
        !self.broken.is_empty() || (!self.pending && !self.failures.is_empty())
    }
}

/// Runs one case.
pub fn run(text: &str) -> Report {
    run_with(text, rulebook::for_year)
}

/// Runs a case's or saved return's household through its own year and another, and lists every
/// result that differs.
pub fn compare(text: &str, other: u16) -> Result<Vec<String>, Vec<String>> {
    compare_with(text, other, rulebook::for_year)
}

/// The year and facts that a finished case expects results for. Nothing for a pending one, or a
/// file that can't be read.
pub fn expects(text: &str) -> Vec<(u16, String)> {
    let Ok(Json::Table(mut table)) = Json::parse(text) else {
        return Vec::new();
    };
    let mut report = Report::default();
    let (_, mut expect) = notes(&mut table, &mut report);
    let (Ok(year), Some(Json::List(list))) = (Reader::start(&mut table), expect.take("expect"))
    else {
        return Vec::new();
    };
    if report.pending || !report.broken.is_empty() {
        return Vec::new();
    }
    // Being blocked isn't a result.
    let fact = |entry: Json| match entry {
        Json::Table(mut entry) if entry.get("value").is_some() => match entry.take("fact") {
            Some(Json::Text(fact)) => Some((year, fact)),
            _ => None,
        },
        _ => None,
    };
    list.into_iter().filter_map(fact).collect()
}

/// The JSON Schema for a year's saved returns.
pub fn schema(year: u16) -> Result<String, String> {
    Ok(save::schema(&rulebook::for_year(year)?).write())
}

fn run_with(text: &str, ruleset: impl Fn(u16) -> Result<Ruleset, String>) -> Report {
    let mut report = Report::default();
    let mut table = match Json::parse(text) {
        Ok(Json::Table(table)) => table,
        Ok(_) => {
            report.broken.push("must be an object".into());
            return report;
        }
        Err(error) => {
            report.broken.push(error);
            return report;
        }
    };
    let (evidence, expect) = notes(&mut table, &mut report);
    let year = match Reader::start(&mut table) {
        Ok(year) => year,
        Err(problems) => {
            report.broken.extend(lines(&problems));
            return report;
        }
    };
    // From here on, a pending case may be waiting for facts that nobody has declared yet.
    match ruleset(year) {
        Ok(ruleset) => report.failures = check(&ruleset, table, expect, &evidence),
        Err(error) => report.failures.push(error),
    }
    report
}

/// Takes everything that says what the case is and where it came from. Returns the evidence and
/// the expected results.
fn notes(table: &mut Table, report: &mut Report) -> (String, Table) {
    let expect = Table(
        table
            .take("expect")
            .map(|json| ("expect".into(), json))
            .into_iter()
            .collect(),
    );
    if !matches!(expect.get("expect"), Some(Json::List(list)) if !list.is_empty()) {
        report
            .broken
            .push("needs `expect`, a list with at least one result".into());
    }
    match table.take("pending") {
        None => {}
        Some(Json::Bool(pending)) => report.pending = pending,
        Some(_) => report.broken.push("`pending` must be true or false".into()),
    }
    let mut text = |name: &str| match table.take(name) {
        None => String::new(),
        Some(Json::Text(text)) if !text.trim().is_empty() => text,
        Some(_) => {
            report.broken.push(format!("`{name}` must be text"));
            String::new()
        }
    };
    report.id = text("id");
    let evidence = text("evidence");
    let (worked_by, source) = (text("worked_by"), text("source"));
    text("note");
    if report.id.is_empty() {
        report.broken.push("needs an `id`".into());
    }
    let (needs_source, needs_worker) = match evidence.as_str() {
        "official" => (true, false),
        "blind-worked" => (true, true),
        "other-engine" => (true, false),
        _ => {
            let known = "`evidence` must be official, blind-worked or other-engine";
            report.broken.push(known.into());
            (false, false)
        }
    };
    if needs_source && source.is_empty() {
        report
            .broken
            .push("needs a `source`: what the answers were worked out from".into());
    }
    if needs_worker && worked_by.is_empty() {
        report.broken.push("needs `worked_by`".into());
    }
    (evidence, expect)
}

/// Every way in which the rules and the case disagree.
fn check(ruleset: &Ruleset, mut table: Table, mut expect: Table, evidence: &str) -> Vec<String> {
    let mut reader = Reader::new(ruleset);
    let answers = reader.answers(&mut table);
    reader.nothing_left(&table, "");
    let expected: Vec<_> = reader
        .optional_tables(&mut expect, "expect")
        .into_iter()
        .filter_map(|(at, entry)| expected(&mut reader, &answers, entry, &at, evidence))
        .collect();
    let problems = reader.finish();
    if !problems.is_empty() {
        return lines(&problems);
    }
    let evaluation = match Evaluation::new(ruleset, &answers) {
        Ok(evaluation) => evaluation,
        Err(problems) => return problems.iter().map(ToString::to_string).collect(),
    };
    let mut failures = Vec::new();
    for (fact, expected) in expected {
        let got = match evaluation.result(&fact) {
            Ok(value) => Outcome::Value(value),
            Err(blocked) => blocked_by(&blocked),
        };
        if got != expected {
            let (expected, got) = (expected.describe(), got.describe());
            failures.push(format!("{fact}: expected {expected}, got {got}"));
        }
    }
    failures
}

/// A result, or the facts behind why there isn't one.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Value(Value),
    Blocked {
        missing: BTreeSet<FactRef>,
        unsupported: BTreeSet<FactRef>,
    },
}

fn blocked_by(blocked: &Blocked) -> Outcome {
    Outcome::Blocked {
        missing: blocked.missing_facts().clone(),
        unsupported: blocked.gaps().iter().map(|gap| gap.fact.clone()).collect(),
    }
}

impl Outcome {
    fn describe(&self) -> String {
        let list = |facts: &BTreeSet<FactRef>| {
            let facts: Vec<_> = facts.iter().map(ToString::to_string).collect();
            facts.join(", ")
        };
        match self {
            Self::Value(value) => describe(value),
            Self::Blocked {
                missing,
                unsupported,
            } => {
                let mut parts = Vec::new();
                if !missing.is_empty() {
                    parts.push(format!("missing {}", list(missing)));
                }
                if !unsupported.is_empty() {
                    parts.push(format!("unsupported {}", list(unsupported)));
                }
                parts.join(" and ")
            }
        }
    }
}

fn describe(value: &Value) -> String {
    match write_value(value) {
        Json::Text(text) => text,
        json => json.write().trim_end().to_owned(),
    }
}

/// Reads one expected result: a `value`, or what blocks it as `missing` and `unsupported`.
fn expected(
    reader: &mut Reader,
    answers: &Answers,
    mut entry: Table,
    at: &str,
    evidence: &str,
) -> Option<(FactRef, Outcome)> {
    let only_return = only_return(answers);
    let fact = reader.fact_ref(&mut entry, at, only_return)?;
    match entry.take("working") {
        Some(Json::Text(text)) if !text.trim().is_empty() => {}
        None if evidence != "blind-worked" => {}
        None => reader.problem(at, "needs `working`, which shows how it was worked out"),
        Some(_) => reader.problem(at, "`working` must be text"),
    }
    let blocked = entry.get("missing").is_some() || entry.get("unsupported").is_some();
    let outcome = if blocked {
        let mut facts = |name: &str| -> BTreeSet<FactRef> {
            let entries = reader.optional_tables(&mut entry, name);
            let mut facts = BTreeSet::new();
            for (inner, mut blocking) in entries {
                let at = format!("{at}.{inner}");
                facts.extend(reader.fact_ref(&mut blocking, &at, only_return));
                reader.nothing_left(&blocking, &at);
            }
            facts
        };
        Some(Outcome::Blocked {
            missing: facts("missing"),
            unsupported: facts("unsupported"),
        })
    } else {
        if entry.get("value").is_none() {
            reader.problem(at, "needs `value`, `missing` or `unsupported`");
        }
        reader.value_of(&mut entry, at, &fact).map(Outcome::Value)
    };
    reader.nothing_left(&entry, at);
    Some((fact, outcome?))
}

fn only_return(answers: &Answers) -> Option<&EntityId> {
    match answers.returns() {
        [only] => Some(&only.id),
        _ => None,
    }
}

fn compare_with(
    text: &str,
    other: u16,
    ruleset: impl Fn(u16) -> Result<Ruleset, String>,
) -> Result<Vec<String>, Vec<String>> {
    let mut table = match Json::parse(text) {
        Ok(Json::Table(table)) => table,
        Ok(_) => return Err(vec!["must be an object".into()]),
        Err(error) => return Err(vec![error]),
    };
    // A case's own entries don't matter here.
    notes(&mut table, &mut Report::default());
    let year = Reader::start(&mut table).map_err(|problems| lines(&problems))?;
    let results = |year: u16| -> Result<BTreeMap<FactRef, Eval<Value>>, Vec<String>> {
        let ruleset = ruleset(year).map_err(|error| vec![error])?;
        let mut reader = Reader::new(&ruleset);
        let mut table = table.clone();
        let answers = reader.answers(&mut table);
        reader.nothing_left(&table, "");
        let problems = reader.finish();
        if !problems.is_empty() {
            let problems = lines(&problems).into_iter();
            return Err(problems.map(|line| format!("in {year}, {line}")).collect());
        }
        let evaluation = Evaluation::new(&ruleset, &answers)
            .map_err(|problems| problems.iter().map(ToString::to_string).collect::<Vec<_>>())?;
        Ok(evaluation.results())
    };
    let (before, after) = (results(year)?, results(other)?);
    let show = |result: Option<&Eval<Value>>| match result {
        None => "nothing".to_owned(),
        Some(Ok(value)) => describe(value),
        Some(Err(blocked)) => blocked_by(blocked).describe(),
    };
    let facts: BTreeSet<_> = before.keys().chain(after.keys()).collect();
    Ok(facts
        .into_iter()
        .filter(|fact| before.get(fact) != after.get(fact))
        .map(|fact| {
            let (old, new) = (show(before.get(fact)), show(after.get(fact)));
            format!("{fact}: {old} in {year}, {new} in {other}")
        })
        .collect())
}

fn lines(problems: &[Problem]) -> Vec<String> {
    problems.iter().map(ToString::to_string).collect()
}

#[cfg(test)]
mod tests;
