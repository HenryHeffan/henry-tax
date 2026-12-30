//! What programs outside this crate can ask for: JSON in, JSON out.
//!
//! The web app uses this through WebAssembly, and the command will use it too. Nothing here
//! panics on bad input: problems with a return are part of the answer.

#[cfg(feature = "pdf")]
mod forms;
mod reply;
#[cfg(test)]
mod tests;
#[cfg(feature = "types")]
mod types;

use crate::engine::{
    AnswerProblem, Basis, By, Evaluation, FactRef, Kind, Ruleset, Scope, Step, Subject, Value,
};
use crate::optimizer::{self, Balance, COMPARED};
use crate::rulebook::{self, RESULTS};
use crate::save::{self, FORMAT, Saved, layout};
#[cfg(feature = "pdf")]
pub use forms::{forms, package, pdf};
use reply::{
    About, Blocker, Compared, ComparedChoice, ComparedOption, ComparedReturn, Description,
    Evaluated, Explained, ExplainedStep, FactDescription, Failed, ListDescription, Outcome,
    Problem, Return, Source,
};
#[cfg(feature = "types")]
pub use types::typescript;

/// The years that can be prepared.
pub fn years() -> Vec<u16> {
    rulebook::YEARS.collect()
}

/// The JSON Schema for a saved return.
pub fn schema(year: u16) -> Result<String, String> {
    Ok(save::schema(&rulebook::for_year(year)?).write())
}

/// Every question, box, code and result for a year, so that a screen never needs its own list.
pub fn describe(year: u16) -> Result<String, String> {
    let ruleset = rulebook::for_year(year)?;
    json(&description(&ruleset))
}

/// Works out a saved return: every result or what blocks it, and what to ask next.
pub fn evaluate(saved: &str) -> Result<String, String> {
    let (saved, ruleset) = match read(saved) {
        Ok(read) => read,
        Err(failed) => return json(&failed),
    };
    let evaluation = match evaluation(&ruleset, &saved) {
        Ok(evaluation) => evaluation,
        Err(failed) => return json(&failed),
    };
    let goals: Vec<FactRef> = saved
        .answers
        .subjects(Scope::Return)
        .iter()
        .flat_map(|subject| {
            let facts = RESULTS
                .iter()
                .flat_map(|result| [result.refund, result.owed]);
            facts.filter_map(|fact| about(&ruleset, fact.as_str(), subject.clone()))
        })
        .collect();
    let list = |facts: std::collections::BTreeSet<FactRef>| facts.iter().map(About::new).collect();
    json(&Evaluated {
        format: FORMAT,
        year: saved.year,
        results: evaluation
            .results()
            .into_iter()
            .map(|(fact, result)| Outcome::new(&fact, result))
            .collect(),
        needed: list(evaluation.needed_now(&goals)),
        possible: list(evaluation.possibly_needed(&goals)),
        not_needed: list(evaluation.not_needed(&goals)),
    })
}

/// What each option of an open choice leads to, over all of the named `returns` together. A choice
/// that can't change them isn't in the reply.
pub fn compare(saved: &str, returns: &[String]) -> Result<String, String> {
    let (saved, ruleset) = match read(saved) {
        Ok(read) => read,
        Err(failed) => return json(&failed),
    };
    let named = returns.iter().map(|name| {
        let found = RESULTS.iter().find(|result| result.name == name);
        found.ok_or_else(|| format!("there is no return called `{name}`"))
    });
    let results = named.collect::<Result<Vec<_>, _>>()?;
    let mut choices = Vec::new();
    for subject in saved.answers.subjects(Scope::Return) {
        let fact = |key: &str| {
            about(&ruleset, key, subject.clone()).ok_or_else(|| format!("there is no fact `{key}`"))
        };
        let balances = (results.iter())
            .map(|result| {
                Ok(Balance {
                    refund: fact(result.refund.as_str())?,
                    owed: fact(result.owed.as_str())?,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        for key in COMPARED {
            let choice = fact(key.as_str())?;
            let tried = match optimizer::compare(&ruleset, &saved.answers, &choice, &balances) {
                Ok(tried) => tried,
                Err(problems) => return json(&unusable(&problems)),
            };
            if tried.is_empty() {
                continue;
            }
            let best = optimizer::best(&tried);
            let About { fact, of } = About::new(&choice);
            choices.push(ComparedChoice {
                fact,
                of,
                best: best.map(|(option, _)| option),
                saves: best.map(|(_, saves)| saves.to_string()),
                options: (tried.into_iter())
                    .map(|tried| ComparedOption {
                        option: tried.option,
                        total: tried.total.map(|total| total.to_string()),
                        returns: (results.iter().zip(tried.owed))
                            .map(|(result, owed)| ComparedReturn {
                                name: result.name,
                                owed: owed.ok().map(|owed| owed.to_string()),
                            })
                            .collect(),
                    })
                    .collect(),
            });
        }
    }
    json(&Compared { choices })
}

/// How a result was worked out: the rules, what they read and what they cite.
pub fn explain(saved: &str, fact: &str, of: &str) -> Result<String, String> {
    let (saved, ruleset) = match read(saved) {
        Ok(read) => read,
        Err(failed) => return json(&failed),
    };
    let evaluation = match evaluation(&ruleset, &saved) {
        Ok(evaluation) => evaluation,
        Err(failed) => return json(&failed),
    };
    let subject = ruleset.subject(of).filter(|subject| {
        // Otherwise a mistyped id would look like something nobody has answered.
        saved.answers.subjects(subject.scope()).contains(subject)
    });
    let Some(subject) = subject else {
        return Err(format!("there is no `{of}` in this return"));
    };
    let Some(fact) = about(&ruleset, fact, subject) else {
        return Err(format!("there is no fact `{fact}` of `{of}`"));
    };
    let steps = evaluation.explain(&fact);
    json(&Explained {
        steps: steps
            .into_iter()
            .map(|step| explained(&ruleset, step))
            .collect(),
    })
}

fn read(text: &str) -> Result<(Saved, Ruleset), Failed> {
    save::read(text, rulebook::for_year).map_err(|problems| Failed {
        problems: problems
            .into_iter()
            .map(|problem| Problem {
                at: problem.at,
                what: problem.what,
            })
            .collect(),
    })
}

fn evaluation<'a>(ruleset: &'a Ruleset, saved: &'a Saved) -> Result<Evaluation<'a>, Failed> {
    Evaluation::new(ruleset, &saved.answers).map_err(|problems| unusable(&problems))
}

fn unusable(problems: &[AnswerProblem]) -> Failed {
    Failed {
        problems: problems
            .iter()
            .map(|problem| Problem {
                at: String::new(),
                what: problem.to_string(),
            })
            .collect(),
    }
}

fn about(ruleset: &Ruleset, fact: &str, subject: Subject) -> Option<FactRef> {
    let info = ruleset.facts().find(|info| info.key.as_str() == fact)?;
    FactRef::about(info, subject)
}

fn description(ruleset: &Ruleset) -> Description {
    let mut facts = Vec::new();
    let mut lists = Vec::new();
    let mut scopes = vec![Scope::Household, Scope::Return, Scope::Person];
    while let Some(scope) = scopes.pop() {
        for (name, info) in layout::fields(ruleset, scope) {
            facts.push(FactDescription {
                fact: info.key.as_str(),
                of: scope_name(scope),
                name,
                kind: info.kind.into(),
                codes: codes(info.kind, ruleset.year()),
                about: info.about,
                question: info.ask,
                hint: info.hint,
                paper: info.label(ruleset.year()),
                can_be_blank: info.label(ruleset.year()).is_some() && info.kind.blank().is_some(),
                choice: info.choice,
            });
        }
        for (name, list) in layout::lists(ruleset, scope) {
            scopes.push(list.scope);
            let complete = ruleset.fact(list.complete);
            lists.push(ListDescription {
                list: scope_name(list.scope),
                inside: scope_name(scope),
                name,
                question: complete.and_then(|fact| fact.ask),
                about: list.about,
                paper: list.label(ruleset.year()),
                complete: list.complete.as_str(),
                owner: list.belongs_to.map(|owner| owner.as_str()),
            });
        }
    }
    let worked_out = ruleset
        .facts()
        .filter(|fact| ruleset.rule(fact.key).is_some());
    Description {
        format: FORMAT,
        year: ruleset.year(),
        facts,
        lists,
        results: worked_out
            .map(|fact| reply::ResultDescription {
                fact: fact.key.as_str(),
                about: fact.about,
                kind: fact.kind.into(),
            })
            .collect(),
        returns: RESULTS
            .iter()
            .map(|result| Return {
                name: result.name,
                refund: result.refund.as_str(),
                owed: result.owed.as_str(),
            })
            .collect(),
    }
}

/// The part of `of` before the ids, such as `person` in `person/p1`.
fn scope_name(scope: Scope) -> &'static str {
    match scope {
        Scope::Household => "household",
        Scope::Return => "return",
        Scope::Person => "person",
        Scope::Dependent => "dependent",
        Scope::Item(list) => list.as_str(),
    }
}

fn codes(kind: Kind, year: u16) -> Vec<&'static str> {
    match kind {
        Kind::Code(codes) => codes
            .iter()
            .filter(|code| code.years.contain(year))
            .map(|code| code.text)
            .collect(),
        _ => Vec::new(),
    }
}

fn explained(ruleset: &Ruleset, step: Step) -> ExplainedStep {
    let info = ruleset.fact(step.fact.key());
    ExplainedStep {
        about: info.map_or("", |info| info.about),
        source: match step.by {
            By::Rule(rule) => match rule.basis {
                Basis::Cite(cite) => Source::Rule { cite },
                Basis::Unsupported { .. } => Source::Limit,
            },
            By::Answer => Source::Answer,
            By::Nothing => Source::Unanswered,
        },
        reads: step.reads.iter().map(About::new).collect(),
        outcome: Outcome::new(&step.fact, step.result),
    }
}

impl Outcome {
    fn new(fact: &FactRef, result: Result<Value, crate::engine::Blocked>) -> Self {
        let About { fact, of } = About::new(fact);
        match result {
            Ok(value) => Self {
                fact,
                of,
                value: Some(save::write_value(&value)),
                blocked: None,
            },
            Err(blocked) => Self {
                fact,
                of,
                value: None,
                blocked: Some(Blocker {
                    missing: blocked.missing_facts().iter().map(About::new).collect(),
                    unsupported: blocked.gaps().iter().map(reply::Gap::new).collect(),
                }),
            },
        }
    }
}

fn json(reply: &impl serde::Serialize) -> Result<String, String> {
    serde_json::to_string(reply).map_err(|error| error.to_string())
}
