//! A form map: which fact goes in which field of one form for one year.
//!
//! It can format, split and repeat values, and mark a box for one answer. It can't calculate, so a
//! line that needs a value no fact holds is listed under `by_hand` until there is one.

use serde::Deserialize;

use super::pdf::Put;
use crate::engine::{
    Blocked, Evaluation, FactInfo, FactRef, Money, Ruleset, Scope, Source, Subject, TaxReturn,
    Value,
};

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FormMap {
    /// What the form is called, such as "Form 1040".
    pub title: String,
    /// The yes or no fact that says whether the return needs this form. Without one, it always does.
    pub needed_if: Option<String>,
    pub lines: Vec<Line>,
    /// Facts about the return that this form doesn't show.
    #[serde(default)]
    pub unplaced: Vec<Unplaced>,
    /// Lines that the user must fill in.
    #[serde(default)]
    pub by_hand: Vec<ByHand>,
}

/// One fact, and where it goes.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    /// The line's label on the form.
    pub label: String,
    pub fact: String,
    /// For a fact about a person: 1 is the first on the return, and 2 is their spouse.
    pub person: Option<usize>,
    pub field: Place,
    pub format: Format,
    /// For dollars: leave the line blank instead of writing 0.
    #[serde(default)]
    pub blank_if_zero: bool,
    /// For a box to mark: the answer it is for. Any other answer leaves it alone.
    pub when: Option<Answer>,
    /// For a box to mark: its name in the PDF, because one field can have several boxes.
    #[serde(rename = "box")]
    pub mark: Option<String>,
}

/// Names of fields in the PDF.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum Place {
    One(String),
    /// For a fact about the items of a list: the field in each row, from the top.
    Rows(Vec<String>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    /// Whole dollars, without commas. Refuses cents and negative amounts.
    Dollars,
    Text,
    /// A date, as `mmddyyyy`.
    Date,
    /// A mark in a box.
    Check,
}

/// A yes or no, or a code.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Answer {
    YesNo(bool),
    Code(String),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unplaced {
    pub fact: String,
    #[allow(dead_code, reason = "a note for people")]
    pub why: String,
    /// The form would be wrong without it if it were anything but zero or no.
    #[serde(default)]
    pub must_be_zero: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ByHand {
    pub label: String,
    /// What belongs there, for the user.
    pub what: String,
}

/// What goes on a form.
#[derive(Clone, Debug, Default)]
pub struct Placed {
    /// Whether the return needs the form. `None` if that isn't known yet.
    pub needed: Option<bool>,
    pub values: Vec<(String, Put)>,
    /// Why some values aren't known.
    pub blocked: Option<Blocked>,
    /// Known values that the form can't show.
    pub problems: Vec<String>,
}

/// One return, and where its values come from.
pub struct Filer<'a> {
    pub ruleset: &'a Ruleset,
    pub evaluation: &'a Evaluation<'a>,
    pub tax_return: &'a TaxReturn,
}

impl FormMap {
    pub fn read(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|error| error.to_string())
    }

    /// Everything this form shows about a return.
    pub fn place(&self, filer: &Filer) -> Placed {
        let mut placed = Placed {
            needed: Some(true),
            ..Placed::default()
        };
        if let Some(fact) = &self.needed_if {
            placed.needed = match placed.value(filer, "needed_if", fact, None) {
                Some(Value::Bool(needed)) => Some(needed),
                Some(_) => {
                    placed.problem("needed_if", "isn't a yes or no");
                    None
                }
                None => None,
            };
            if placed.needed == Some(false) {
                return placed;
            }
        }
        for line in &self.lines {
            placed.line(filer, line);
        }
        for unplaced in self.unplaced.iter().filter(|fact| fact.must_be_zero) {
            let value = placed.value(filer, "this form", &unplaced.fact, None);
            if value.is_some_and(|value| !is_zero(&value)) {
                placed.problem(
                    &unplaced.fact,
                    "isn't zero, and this form can't show it yet",
                );
            }
        }
        placed
    }
}

impl Placed {
    /// Adds what stands in the way of a fact.
    pub fn block(&mut self, blocked: Blocked) {
        self.blocked = Some(match self.blocked.take() {
            Some(others) => others.and(blocked),
            None => blocked,
        });
    }

    fn problem(&mut self, label: &str, what: impl std::fmt::Display) {
        self.problems.push(format!("{label}: {what}"));
    }

    /// A fact about the return, the household or a person. `None` if it isn't known.
    fn value(
        &mut self,
        filer: &Filer,
        label: &str,
        fact: &str,
        person: Option<usize>,
    ) -> Option<Value> {
        let subject = info(filer.ruleset, fact).and_then(|info| match (info.scope, person) {
            (Scope::Household, None) => Some(Subject::Household),
            (Scope::Return, None) => Some(Subject::Return(filer.tax_return.id.clone())),
            (Scope::Person, Some(person)) => {
                let person = filer.tax_return.people.get(person.checked_sub(1)?)?;
                Some(Subject::Person(person.clone()))
            }
            _ => None,
        });
        if subject.is_none() {
            self.problem(label, format!("there is no fact `{fact}` to put here"));
        }
        self.about(filer, fact, subject?)
    }

    fn about(&mut self, filer: &Filer, fact: &str, subject: Subject) -> Option<Value> {
        let fact = FactRef::about(info(filer.ruleset, fact)?, subject)?;
        match filer.evaluation.result(&fact) {
            Ok(value) => Some(value),
            Err(blocked) => {
                self.block(blocked);
                None
            }
        }
    }

    fn line(&mut self, filer: &Filer, line: &Line) {
        let label = &line.label;
        let field = match &line.field {
            Place::One(field) => field,
            Place::Rows(fields) => return self.rows(filer, line, fields),
        };
        if (line.person).is_some_and(|person| person > filer.tax_return.people.len()) {
            return;
        }
        if let Some(value) = self.value(filer, label, &line.fact, line.person) {
            self.put(line, field, &value);
        }
    }

    fn rows(&mut self, filer: &Filer, line: &Line, fields: &[String]) {
        let Some(info) = info(filer.ruleset, &line.fact) else {
            return self.problem(&line.label, format!("there is no fact `{}`", line.fact));
        };
        let holder = Subject::Return(filer.tax_return.id.clone());
        let found = filer.evaluation.below(&holder, info.scope);
        if let Some(blocked) = found.unfinished {
            self.block(blocked);
        }
        if found.items.len() > fields.len() {
            // A continuation sheet would go here, if the form's instructions allow one.
            self.problem(
                &line.label,
                "there are more of these than the form has rows",
            );
        }
        for (item, field) in found.items.into_iter().zip(fields) {
            if let Some(value) = self.about(filer, &line.fact, item) {
                self.put(line, field, &value);
            }
        }
    }

    fn put(&mut self, line: &Line, field: &str, value: &Value) {
        match line.write(value) {
            Ok(Some(put)) => self.values.push((field.to_owned(), put)),
            Ok(None) => {}
            Err(problem) => self.problem(&line.label, problem),
        }
    }
}

impl Line {
    /// What to write for a value. `None` leaves the field alone.
    fn write(&self, value: &Value) -> Result<Option<Put>, String> {
        let text = match (self.format, value) {
            (Format::Dollars, Value::Money(amount)) => {
                if self.blank_if_zero && *amount == Money::ZERO {
                    return Ok(None);
                }
                if *amount < Money::ZERO {
                    return Err(format!("can't show the negative amount {amount} yet"));
                }
                let amount = amount.to_string();
                let dollars = amount.strip_suffix(".00").ok_or_else(|| {
                    format!("{amount} has cents, and the form takes whole dollars")
                })?;
                dollars.to_owned()
            }
            (Format::Text, Value::Text(text)) => text.clone(),
            (Format::Date, Value::Date(date)) => {
                format!("{:02}{:02}{:04}", date.month(), date.day(), date.year())
            }
            (Format::Check, value) => {
                let matches = match (&self.when, value) {
                    (Some(Answer::YesNo(when)), Value::Bool(value)) => when == value,
                    (Some(Answer::Code(when)), Value::Code(value)) => when == value,
                    _ => return Err("the box is for another kind of answer".into()),
                };
                let mark = self.mark.clone().ok_or("the map doesn't name the box")?;
                return Ok(matches.then_some(Put::Check(mark)));
            }
            _ => return Err("the fact is of another kind".into()),
        };
        Ok(Some(Put::Text(text)))
    }
}

fn is_zero(value: &Value) -> bool {
    matches!(value, Value::Bool(false)) || *value == Value::Money(Money::ZERO)
}

pub fn info<'a>(ruleset: &'a Ruleset, fact: &str) -> Option<&'a FactInfo> {
    ruleset.facts().find(|info| info.key.as_str() == fact)
}
