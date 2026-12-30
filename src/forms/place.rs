//! Puts the facts about one return on a form, as its map says.

use super::map::{Answer, ByHand, FormMap, Format, Line, Pick, Place, Records};
use super::pdf::{Put, to_latin_1};
use crate::engine::{
    Blocked, Evaluation, FactInfo, FactRef, Money, Ruleset, Scope, Source, Subject, TaxReturn,
    Value,
};

/// What goes on a form.
#[derive(Clone, Debug, Default)]
pub struct Placed {
    /// Whether the return needs the form. `None` if that isn't known yet.
    pub needed: Option<bool>,
    /// The field and value of everything on each copy of the form.
    pub copies: Vec<Vec<(String, Put)>>,
    /// Why some values aren't known.
    pub blocked: Option<Blocked>,
    /// Known values that the form can't show.
    pub problems: Vec<String>,
    /// What the user must fill in.
    pub by_hand: Vec<ByHand>,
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
            copies: vec![Vec::new()],
            by_hand: self.by_hand.clone(),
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
        if let Some(records) = &self.records {
            placed.records(filer, records);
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
            Place::RowsInRecords(_) => return self.problem(label, "isn't in a record"),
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
            self.put(0, label, line, field, &value);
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
                self.put(0, &line.label, line, field, &value);
            }
        }
    }

    /// One record for each item, and more for an item whose rows go on.
    fn records(&mut self, filer: &Filer, records: &Records) {
        let mut lists = filer.ruleset.lists().iter().map(|list| list.scope);
        let scope =
            lists.find(|scope| matches!(scope, Scope::Item(key) if key.as_str() == records.list));
        let Some(scope) = scope.filter(|_| records.per_copy > 0) else {
            return self.problem("records", format!("there is no list `{}`", records.list));
        };
        let holder = Subject::Return(filer.tax_return.id.clone());
        let found = filer.evaluation.below(&holder, scope);
        if let Some(blocked) = found.unfinished {
            self.block(blocked);
        }
        let mut next = 0;
        for item in found.items {
            if let Some(having) = &records.having {
                let mut rows = self.picked(filer, &item, &having.amount, Some(&having.row), None);
                rows.retain(|row| {
                    let amount = self.about(filer, &having.amount, row.clone());
                    amount.is_some_and(|amount| !is_zero(&amount))
                });
                if rows.is_empty() {
                    continue;
                }
            }
            next += self.record(filer, records, &item, next);
        }
    }

    /// Fills in the records for one item, from the one with this number, and says how many it took.
    fn record(&mut self, filer: &Filer, records: &Records, item: &Subject, first: usize) -> usize {
        let place = |record: usize| (record / records.per_copy, record % records.per_copy);
        let name = |record: usize| match place(record) {
            (0, at) => format!("Record {}", at + 1),
            (copy, at) => format!("Copy {}, record {}", copy + 1, at + 1),
        };
        let mut taken = 1;
        for line in &records.lines {
            let Place::RowsInRecords(fields) = &line.field else {
                continue;
            };
            let label = format!("{}, {}", name(first), line.label);
            let (only, except) = (line.only.as_ref(), line.except.as_ref());
            let rows = self.picked(filer, item, &line.fact, only, except);
            let size = fields.first().map_or(1, Vec::len).max(1);
            if line.goes_on {
                taken = taken.max(rows.len().div_ceil(size));
            } else if rows.len() > size {
                self.problem(&label, "there are more of these than the form has rows");
            }
            for (number, row) in rows.into_iter().enumerate() {
                let (copy, at) = place(first + number / size);
                let field = fields.get(at).and_then(|fields| fields.get(number % size));
                if number >= size && !line.goes_on {
                    break;
                }
                if let (Some(field), Some(value)) = (field, self.about(filer, &line.fact, row)) {
                    self.put(copy, &label, line, field, &value);
                }
            }
        }
        for line in &records.lines {
            let Place::Rows(fields) = &line.field else {
                continue;
            };
            let Some(value) = self.about(filer, &line.fact, item.clone()) else {
                continue;
            };
            for record in first..first + if line.again { taken } else { 1 } {
                let (copy, at) = place(record);
                if let Some(field) = fields.get(at) {
                    self.put(
                        copy,
                        &format!("{}, {}", name(record), line.label),
                        line,
                        field,
                        &value,
                    );
                }
            }
        }
        for unplaced in records.unplaced.iter().filter(|fact| fact.must_be_zero) {
            let value = self.about(filer, &unplaced.fact, item.clone());
            if value.is_some_and(|value| !is_zero(&value)) {
                self.problem(
                    &format!("{}, {}", name(first), unplaced.fact),
                    "isn't zero, and this form can't show it yet",
                );
            }
        }
        let whose = match filer.evaluation.above(item, Scope::Person) {
            Ok(Some(Subject::Person(owner))) if filer.tax_return.people.first() == Some(&owner) => {
                "the first person on the return"
            }
            Ok(Some(_)) => "the second person on the return",
            _ => "the person it belongs to",
        };
        for record in first..first + taken {
            let what = records.by_hand.replace("{whose}", whose);
            self.by_hand.push(ByHand {
                label: name(record),
                what: if record == first {
                    what
                } else {
                    format!("This goes on with {}. {what}", name(first).to_lowercase())
                },
            });
        }
        taken
    }

    /// The rows in an item that hold this fact, if their codes are the right ones.
    fn picked(
        &mut self,
        filer: &Filer,
        item: &Subject,
        fact: &str,
        only: Option<&Pick>,
        except: Option<&Pick>,
    ) -> Vec<Subject> {
        let Some(info) = info(filer.ruleset, fact) else {
            self.problem(fact, "there is no such fact");
            return Vec::new();
        };
        let found = filer.evaluation.below(item, info.scope);
        if let Some(blocked) = found.unfinished {
            self.block(blocked);
        }
        let mut rows = found.items;
        for (pick, wanted) in [(only, true), (except, false)] {
            let Some(pick) = pick else {
                continue;
            };
            rows.retain(|row| match self.about(filer, &pick.fact, row.clone()) {
                Some(Value::Code(code)) => pick.codes.iter().any(|known| known == code) == wanted,
                _ => false,
            });
        }
        rows
    }

    fn put(&mut self, copy: usize, label: &str, line: &Line, field: &str, value: &Value) {
        match line.write(value) {
            Ok(Some(put)) => {
                if self.copies.len() <= copy {
                    self.copies.resize(copy + 1, Vec::new());
                }
                if let Some(values) = self.copies.get_mut(copy) {
                    values.push((field.to_owned(), put));
                }
            }
            Ok(None) => {}
            Err(problem) => self.problem(label, problem),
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
            (Format::Text, Value::Text(text)) => plain(text),
            (Format::Text, Value::Count(count)) => count.to_string(),
            (Format::Text, Value::Code(code)) => match &self.words {
                None => (*code).to_owned(),
                Some(words) => words
                    .get(*code)
                    .ok_or_else(|| format!("we don't know how to write `{code}` here"))?
                    .clone(),
            },
            (Format::Digits, Value::Text(text)) => {
                let digits = text.replace(['-', ' '], "");
                if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
                    return Err(format!("`{text}` isn't a number"));
                }
                digits
            }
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
        if let Some(longest) = self.longest
            && text.chars().count() > longest
        {
            return Err(format!(
                "`{text}` is longer than the {longest} characters that fit, so shorten it"
            ));
        }
        to_latin_1(&text).map_err(|error| format!("`{text}`: {error}, so type it another way"))?;
        // A box that is blank on the paper is blank here.
        Ok((!text.is_empty()).then_some(Put::Text(text)))
    }
}

/// Text with the quotes and dashes that forms can show, because many keyboards change them.
fn plain(text: &str) -> String {
    let letters = text.trim().chars().map(|letter| match letter {
        '\u{2018}' | '\u{2019}' => '\'',
        '\u{201c}' | '\u{201d}' => '"',
        '\u{2010}'..='\u{2015}' => '-',
        '\u{a0}' => ' ',
        _ => letter,
    });
    letters.collect()
}

fn is_zero(value: &Value) -> bool {
    matches!(value, Value::Bool(false) | Value::Count(0)) || *value == Value::Money(Money::ZERO)
}

pub fn info<'a>(ruleset: &'a Ruleset, fact: &str) -> Option<&'a FactInfo> {
    ruleset.facts().find(|info| info.key.as_str() == fact)
}
