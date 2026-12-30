//! Puts the facts about one return on a form, as its map says.

use super::map::{Answer, FormMap, Format, Line, Place};
use super::pdf::Put;
use crate::engine::{
    Blocked, Evaluation, FactInfo, FactRef, Money, Ruleset, Scope, Source, Subject, TaxReturn,
    Value,
};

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
    /// Whether everything on the form is known, and the return needs it.
    pub fn is_ready(&self) -> bool {
        self.needed == Some(true) && self.blocked.is_none() && self.problems.is_empty()
    }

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
        if let Some(other) = &line.blank_unless {
            // If it isn't known, neither is whether the line is blank.
            let Some(other) = self.value(filer, label, other, None) else {
                return;
            };
            if is_zero(&other) {
                return;
            }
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
