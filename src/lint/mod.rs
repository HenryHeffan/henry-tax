//! Checks the rule graph for every year and jurisdiction, without running a return.
//!
//! The compiler and `Ruleset` already refuse much of what could go wrong. This adds what can only
//! be seen by looking at everything together.

mod exceptions;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::ops::RangeInclusive;

use crate::cases;
use crate::engine::{Basis, FactKey, Kind, Module, Outcome, Rule, Ruleset, Scope};
use crate::forms;
use crate::rulebook;

/// Where the facts live that people and documents tell us.
const WORLD: &str = "facts";
/// Federal rules, which states may read.
const FEDERAL: &str = "us";

/// Checks from the spec that need something no task has added yet.
pub const NOT_CHECKED_YET: &[(&str, &str)] = &[
    ("every citation is in the list of official sources", "F8"),
    (
        "every form line is mapped, unsupported or not needed",
        "F10",
    ),
    ("every form map matches a real field", "F7"),
    (
        "every rule is signed off for a year marked for release",
        "gate 2",
    ),
];

/// Something wrong with the rules.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Problem {
    pub check: Check,
    /// The fact, rule, number or set of codes it is about.
    pub about: String,
    pub what: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: `{}` {}", self.check, self.about, self.what)
    }
}

/// Which check found a problem.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Check {
    /// `Ruleset` refused the year: a loop, two rules for a fact, or a missing fact or number.
    YearFitsTogether,
    /// A derived fact has no rule, or a gap between the years it has one for.
    EveryFactHasARule,
    /// A rule reads another state's facts, or a federal rule reads a state's.
    AllowedNamespaces,
    /// Nothing reads a fact or a number.
    EverythingIsUsed,
    /// A fact that people tell us has no question or box.
    EveryFactHasAQuestion,
    /// A set of codes has no outcomes, or a rule doesn't do what its outcome says.
    EveryCodeHasAnOutcome,
    /// No finished test case expects a result that a rule gives.
    EveryRuleHasACase,
    /// An exception that isn't needed.
    ExceptionsAreNeeded,
}

/// A problem to accept.
#[derive(Clone, Copy, Debug)]
struct Exception {
    check: Check,
    about: &'static str,
    #[expect(dead_code, reason = "for people to read")]
    reason: &'static str,
}

/// Everything the linter looks at.
struct Input<'a> {
    modules: &'a [Module],
    years: RangeInclusive<u16>,
    world: &'a str,
    federal: &'a str,
    /// The facts that finished test cases expect, with the year of the case.
    expected: BTreeSet<(u16, String)>,
    /// Facts that are used outside the rules, such as on a form.
    outputs: BTreeSet<FactKey>,
    exceptions: &'a [Exception],
}

/// Checks the real rules. `cases` holds the text of every test case.
pub fn run(cases: &[String]) -> Vec<Problem> {
    check(&Input {
        modules: rulebook::MODULES,
        years: rulebook::YEARS,
        world: WORLD,
        federal: FEDERAL,
        expected: cases.iter().flat_map(|case| cases::expects(case)).collect(),
        outputs: outputs(),
        exceptions: exceptions::EXCEPTIONS,
    })
}

/// Facts that forms show. Without them, if a map can't be read, many facts have no use.
fn outputs() -> BTreeSet<FactKey> {
    let shown = forms::facts().unwrap_or_default();
    let modules = rulebook::MODULES.iter();
    modules
        .flat_map(|module| module.facts.iter().copied().flatten())
        .map(|fact| fact.key)
        .filter(|key| shown.contains(key.as_str()))
        .collect()
}

fn check(input: &Input) -> Vec<Problem> {
    let mut problems = BTreeSet::new();
    let mut report = |check, about: &str, what: String| {
        problems.insert(Problem {
            check,
            about: about.to_owned(),
            what,
        });
    };
    years_fit_together(input, &mut report);
    facts_have_rules(input, &mut report);
    namespaces(input, &mut report);
    everything_is_used(input, &mut report);
    facts_have_questions(input, &mut report);
    codes_have_outcomes(input, &mut report);
    rules_have_cases(input, &mut report);

    let accepts = |exception: &Exception, problem: &Problem| {
        exception.check == problem.check && exception.about == problem.about
    };
    let found = problems.clone();
    problems.retain(|problem| !input.exceptions.iter().any(|e| accepts(e, problem)));
    for exception in input.exceptions {
        if !found.iter().any(|problem| accepts(exception, problem)) {
            problems.insert(Problem {
                check: Check::ExceptionsAreNeeded,
                about: exception.about.to_owned(),
                what: format!("has no problem with {:?} any more", exception.check),
            });
        }
    }
    problems.into_iter().collect()
}

type Report<'a> = &'a mut dyn FnMut(Check, &str, String);

fn rules<'a>(input: &Input<'a>) -> impl Iterator<Item = &'a Rule> + use<'a> {
    let modules = input.modules;
    modules
        .iter()
        .flat_map(|module| module.rules.iter().copied().flatten())
}

fn facts<'a>(input: &Input<'a>) -> impl Iterator<Item = &'a crate::engine::FactInfo> + use<'a> {
    let modules = input.modules;
    modules
        .iter()
        .flat_map(|module| module.facts.iter().copied().flatten())
}

fn years_fit_together(input: &Input, report: Report) {
    let mut found: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for year in input.years.clone() {
        for problem in Ruleset::new(year, input.modules, &[])
            .err()
            .unwrap_or_default()
        {
            found
                .entry(problem.to_string())
                .or_default()
                .push(year.to_string());
        }
    }
    for (problem, years) in found {
        report(Check::YearFitsTogether, &years.join(", "), problem);
    }
}

fn facts_have_rules(input: &Input, report: Report) {
    for fact in facts(input) {
        let mut covered = Vec::new();
        for rule in rules(input).filter(|rule| rule.fact == fact.key) {
            covered.extend(input.years.clone().filter(|year| rule.years.contain(*year)));
        }
        let about = fact.key.as_str();
        if fact.key.namespace() == input.world {
            if !covered.is_empty() {
                let what = "is something people tell us, so no rule should produce it";
                report(Check::EveryFactHasARule, about, what.into());
            }
            continue;
        }
        let (Some(first), Some(last)) = (covered.iter().min(), covered.iter().max()) else {
            report(
                Check::EveryFactHasARule,
                about,
                "has no rule in any year".into(),
            );
            continue;
        };
        for year in *first..=*last {
            if !covered.contains(&year) {
                report(
                    Check::EveryFactHasARule,
                    about,
                    format!("has no rule for {year}"),
                );
            }
        }
    }
}

fn namespaces(input: &Input, report: Report) {
    for rule in rules(input) {
        let own = rule.fact.namespace();
        let numbers = rule
            .params
            .iter()
            .copied()
            .flatten()
            .map(|number| number.key);
        let read = rule.inputs.iter().copied().flatten().map(|read| read.fact);
        for key in read.chain(numbers) {
            let from = key.namespace();
            if ![own, input.world, input.federal].contains(&from) {
                let what = format!("reads `{key}`, but `{own}` may not read `{from}`");
                report(Check::AllowedNamespaces, rule.name, what);
            }
        }
    }
}

fn everything_is_used(input: &Input, report: Report) {
    let mut used = input.outputs.clone();
    let lists = || {
        input
            .modules
            .iter()
            .flat_map(|module| module.lists.iter().copied().flatten())
    };
    for read in rules(input).flat_map(|rule| rule.inputs.iter().copied().flatten()) {
        used.insert(read.fact);
        // Reading a list also reads whether it is finished, and whose its items are.
        for list in lists() {
            let holds = |scope| match (list.scope, scope) {
                (Scope::Item(outer), Scope::Item(inner)) => {
                    outer == inner || inner.parent() == Some(outer)
                }
                (outer, inner) => outer == inner,
            };
            if holds(read.scope) || read.each.is_some_and(holds) {
                used.insert(list.complete);
                used.extend(list.belongs_to);
            }
        }
    }
    for fact in facts(input).filter(|fact| !used.contains(&fact.key)) {
        let what = "isn't read by any rule or shown on any form";
        report(Check::EverythingIsUsed, fact.key.as_str(), what.into());
    }
    for number in input
        .modules
        .iter()
        .flat_map(|module| module.params.iter().copied().flatten())
    {
        for year in input
            .years
            .clone()
            .filter(|year| number.source(*year).is_some())
        {
            let read = rules(input).any(|rule| {
                rule.years.contain(year)
                    && rule
                        .params
                        .iter()
                        .copied()
                        .flatten()
                        .any(|read| read.key == number.key)
            });
            if !read {
                let what = format!("has a number for {year} that no rule reads");
                report(Check::EverythingIsUsed, number.key.as_str(), what);
            }
        }
    }
}

fn facts_have_questions(input: &Input, report: Report) {
    let told = facts(input).filter(|fact| fact.key.namespace() == input.world);
    for fact in told {
        if input
            .years
            .clone()
            .any(|year| fact.question(year).is_none())
        {
            let what = "needs a question, as in `#[ask(\"...\")]`, or a box in every year";
            report(Check::EveryFactHasAQuestion, fact.key.as_str(), what.into());
        }
    }
}

fn codes_have_outcomes(input: &Input, report: Report) {
    let sets = || input.modules.iter().flat_map(|module| module.outcomes);
    for fact in facts(input).filter(|fact| !fact.choice) {
        if let Kind::Code(_) = fact.kind
            && !sets().any(|set| set.codes == fact.kind)
        {
            let what = "holds codes that need `outcomes!`";
            report(Check::EveryCodeHasAnOutcome, fact.key.as_str(), what.into());
        }
    }
    for set in sets() {
        let Kind::Code(codes) = set.codes else {
            continue;
        };
        let holds: BTreeSet<_> = (facts(input).filter(|fact| fact.kind == set.codes))
            .map(|fact| fact.key)
            .collect();
        for (text, outcome) in set.outcomes {
            let Outcome::Rule(rule) = outcome else {
                continue;
            };
            if !rule
                .inputs
                .iter()
                .copied()
                .flatten()
                .any(|read| holds.contains(&read.fact))
            {
                let what = format!("should read the code `{text}`, but reads no such codes");
                report(Check::EveryCodeHasAnOutcome, rule.name, what);
            }
            let used = |year: &u16| {
                let mut codes = codes.iter().filter(|code| code.text == *text);
                codes.any(|code| code.years.contain(*year))
            };
            // Another version of the rule may cover the other years.
            let covered = |year: &u16| {
                rules(input).any(|other| other.fact == rule.fact && other.years.contain(*year))
            };
            for year in input
                .years
                .clone()
                .filter(|year| used(year) && !covered(year))
            {
                let what = format!("should read the code `{text}`, but not for {year}");
                report(Check::EveryCodeHasAnOutcome, rule.name, what);
            }
        }
    }
}

fn rules_have_cases(input: &Input, report: Report) {
    for rule in rules(input) {
        // Nothing to work out: it only says that we can't.
        if let Basis::Unsupported { .. } = rule.basis {
            continue;
        }
        let tested = (input.expected.iter())
            .any(|(year, fact)| fact == rule.fact.as_str() && rule.years.contain(*year));
        if !tested {
            // The fact is named too, because two states can have rules with the same name.
            let what = format!("has no finished test case that expects `{}`", rule.fact);
            report(Check::EveryRuleHasACase, rule.name, what);
        }
    }
}

#[cfg(test)]
mod tests;
