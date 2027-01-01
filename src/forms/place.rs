//! Puts the facts about one return on a form, as its map says.

use super::map::{Answer, ByHand, FormMap, Format, Line, Loss, Pick, Place, Records, list_name};
use super::pdf::{Put, to_latin_1};
use crate::engine::{
    Blocked, Evaluation, FactInfo, FactRef, Money, Ruleset, Scope, Source, Subject, TaxReturn,
    Value,
};

const FIRST_NAME: &str = "facts.identity.first_name";
const MIDDLE_INITIAL: &str = "facts.identity.middle_initial";
const LAST_NAME: &str = "facts.identity.last_name";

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
    /// The optional details that the form shows, in the order of its lines.
    pub details: Vec<Detail>,
}

/// Something about the filer that a form shows, and that no result depends on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detail {
    pub fact: FactRef,
    pub known: bool,
    /// Whether some people don't have one, so that nothing is wrong when it isn't known.
    pub may_be_blank: bool,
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
        // How many copies there are depends on the records.
        for line in self.lines.iter().filter(|line| !line.each_copy) {
            placed.line(filer, line, 0);
        }
        let (mut taken, mut last) = (Vec::new(), 0);
        for records in &self.records {
            let first = if records.own_records { 0 } else { last };
            last = placed.records(filer, records, first);
            // One with places of its own that needs no more, such as a child's name by the filing status, isn't
            // part of a list that goes on somewhere else.
            if !(records.own_records && records.rest_not_needed) {
                taken.push((records.list.as_str(), last));
            }
        }
        let by_hand = self.by_hand.iter();
        let by_hand = by_hand.filter(|by_hand| {
            let about = |list: &str| by_hand.list.as_deref().is_none_or(|only| only == list);
            let mut taken = taken.iter().filter(|(list, _)| about(list));
            by_hand
                .if_records_over
                .is_none_or(|most| taken.any(|(_, taken)| *taken > most))
        });
        placed.by_hand.extend(by_hand.cloned());
        for line in self.lines.iter().filter(|line| line.each_copy) {
            for copy in 0..placed.copies.len() {
                placed.line(filer, line, copy);
            }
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

impl Filer<'_> {
    /// A detail that nothing depends on. `None` if it was left out, or is blank.
    fn detail(&self, fact: &str, subject: &Subject) -> Option<Value> {
        let fact = FactRef::about(info(self.ruleset, fact)?, subject.clone())?;
        let value = self.evaluation.result(&fact).ok()?;
        (!matches!(&value, Value::Text(text) if text.trim().is_empty())).then_some(value)
    }

    /// Someone's first name and middle initial.
    fn first_and_middle(&self, person: &Subject) -> Option<String> {
        let Value::Text(mut name) = self.detail(FIRST_NAME, person)? else {
            return None;
        };
        if let Some(Value::Text(middle)) = self.detail(MIDDLE_INITIAL, person) {
            name = format!("{} {}", name.trim(), middle.trim());
        }
        Some(name)
    }

    /// The full names of everyone on the return. `None` if any part of one is missing.
    fn names(&self) -> Option<String> {
        let people = self.tax_return.people.iter().cloned().map(Subject::Person);
        let names = people.map(|person| {
            let Value::Text(last) = self.detail(LAST_NAME, &person)? else {
                return None;
            };
            Some(format!(
                "{} {}",
                self.first_and_middle(&person)?,
                last.trim()
            ))
        });
        Some(names.collect::<Option<Vec<_>>>()?.join(" & "))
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

    fn line(&mut self, filer: &Filer, line: &Line, copy: usize) {
        let label = &line.label;
        let field = match &line.field {
            Place::One(field) => field.as_str(),
            Place::Rows(fields) => return self.rows(filer, line, fields),
            Place::RowsInRecords(_) => return self.problem(label, "isn't in a record"),
            // Put where it goes below.
            Place::Spot { .. } => "",
        };
        if (line.person).is_some_and(|person| person > filer.tax_return.people.len()) {
            return;
        }
        if !self.applies(filer, line) {
            return;
        }
        if line.format == Format::Amounts {
            return self.amounts(filer, line, field, copy);
        }
        if !line.optional {
            let value = self.value(filer, label, &line.fact, line.person);
            let beside = (line.but_zero_beside.as_ref())
                .and_then(|other| self.value(filer, label, other, None))
                .is_some_and(|other| !is_zero(&other));
            if let Some(value) = value {
                if beside {
                    let line = Line {
                        blank_if_zero: false,
                        ..line.clone()
                    };
                    self.put(copy, label, &line, field, &value);
                } else {
                    self.put(copy, label, line, field, &value);
                }
            }
            return;
        }
        let person = line.person.and_then(|person| {
            let person = filer.tax_return.people.get(person.checked_sub(1)?)?;
            Some(Subject::Person(person.clone()))
        });
        let subject = person.unwrap_or_else(|| Subject::Return(filer.tax_return.id.clone()));
        let value = match line.format {
            Format::Names => {
                for person in filer.tax_return.people.iter().cloned() {
                    self.first_and_middle(filer, &Subject::Person(person.clone()));
                    self.detail(filer, LAST_NAME, &Subject::Person(person), false);
                }
                filer.names().map(Value::Text)
            }
            Format::FirstAndMiddle => {
                self.first_and_middle(filer, &subject);
                filer.first_and_middle(&subject).map(Value::Text)
            }
            _ => self.detail(filer, &line.fact, &subject, line.may_be_blank),
        };
        if let Some(mut value) = value {
            self.add_more(filer, line, &subject, &mut value);
            self.put_detail(copy, label, line, field, &value);
        }
    }

    /// Whether other answers say that the line has something on it.
    fn applies(&mut self, filer: &Filer, line: &Line) -> bool {
        for other in line.blank_unless.iter().chain(&line.and_unless) {
            let other = if line.optional {
                self.condition(filer, other)
            } else {
                // If it isn't known, neither is whether the line is blank.
                self.value(filer, &line.label, other, None)
            };
            if other.is_none_or(|other| is_zero(&other)) {
                return false;
            }
        }
        let Some(only) = &line.only else {
            return true;
        };
        let scope = info(filer.ruleset, &only.fact).map(|info| info.scope);
        let person = (scope == Some(Scope::Person)).then(|| line.person.unwrap_or(1));
        let other = if line.optional && person.is_none() {
            self.condition(filer, &only.fact)
        } else {
            self.value(filer, &line.label, &only.fact, person)
        };
        matches!(other, Some(Value::Code(code)) if only.codes.iter().any(|known| known == code))
    }

    /// What decides whether there is an optional line. An answer from the user is one of the form's
    /// details too, because without it nobody would ask for the rest.
    fn condition(&mut self, filer: &Filer, fact: &str) -> Option<Value> {
        let subject = Subject::Return(filer.tax_return.id.clone());
        let asked =
            info(filer.ruleset, fact).is_some_and(|info| filer.ruleset.rule(info.key).is_none());
        if asked {
            self.detail(filer, fact, &subject, false)
        } else {
            filer.detail(fact, &subject)
        }
    }

    /// The name and amount of each part.
    fn amounts(&mut self, filer: &Filer, line: &Line, field: &str, copy: usize) {
        let mut parts = Vec::new();
        for part in &line.parts {
            match self.value(filer, &line.label, &part.fact, None) {
                Some(Value::Money(amount)) if amount != Money::ZERO => {
                    let amount = amount.to_string();
                    let amount = amount.strip_suffix(".00").unwrap_or(&amount);
                    parts.push(format!("{} {amount}", part.name));
                }
                Some(Value::Money(_)) => {}
                Some(_) => return self.problem(&line.label, "the fact is of another kind"),
                None => return,
            }
        }
        self.put_detail(
            copy,
            &line.label,
            line,
            field,
            &Value::Text(parts.join(", ")),
        );
    }

    /// Puts the line's other fact after its own.
    fn add_more(&mut self, filer: &Filer, line: &Line, subject: &Subject, value: &mut Value) {
        if let Some(and) = &line.and
            && let Some(Value::Text(and)) =
                self.detail(filer, and, subject, line.optional && !line.full_name)
            && let Value::Text(text) = value
        {
            let between = match (line.full_name, line.below) {
                (true, _) => " ",
                (_, true) => "\n",
                _ => ", ",
            };
            *text = format!("{}{between}{}", text.trim(), and.trim());
        }
    }

    fn first_and_middle(&mut self, filer: &Filer, person: &Subject) {
        self.detail(filer, FIRST_NAME, person, false);
        self.detail(filer, MIDDLE_INITIAL, person, true);
    }

    /// Looks up a detail, and remembers that the form shows it.
    fn detail(
        &mut self,
        filer: &Filer,
        fact: &str,
        subject: &Subject,
        may_be_blank: bool,
    ) -> Option<Value> {
        let about = FactRef::about(info(filer.ruleset, fact)?, subject.clone())?;
        // A box that is blank on the paper is known.
        let known = filer.evaluation.result(&about).is_ok();
        if !self.details.iter().any(|detail| detail.fact == about) {
            self.details.push(Detail {
                fact: about,
                known,
                may_be_blank,
            });
        }
        filer.detail(fact, subject)
    }

    // Such as a long name. It can't be made shorter, but there may be room beside the box.
    fn too_long(&mut self, label: &str, line: &Line, text: &str) {
        self.by_hand.push(ByHand {
                label: label.to_owned(),
                what: if line.format == Format::Amounts {
                    format!("`{text}` is too long for the box. List them on a separate sheet with your name and Social Security number, and send it with this form")
                } else {
                    format!("`{text}`, because it is too long for us to fit")
                },
                if_records_over: None,
                list: None,
            });
    }

    fn put_detail(&mut self, copy: usize, label: &str, line: &Line, field: &str, value: &Value) {
        if let (Value::Text(text), Some(longest)) = (value, line.longest)
            && text.chars().count() > longest
        {
            self.too_long(label, line, text);
            return;
        }
        self.put(copy, label, line, field, value);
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

    /// One record for each item, and more for an item whose rows go on. The first is the one with
    /// this number. Says how many are taken after that.
    fn records(&mut self, filer: &Filer, records: &Records, mut next: usize) -> usize {
        let lists = filer.ruleset.lists().iter().map(|list| list.scope);
        let mut lists = lists.chain([Scope::Person]);
        let scope = lists.find(|scope| list_name(*scope) == Some(records.list.as_str()));
        let Some(scope) = scope.filter(|_| records.per_copy > 0) else {
            self.problem("records", format!("there is no list `{}`", records.list));
            return next;
        };
        let holder = Subject::Return(filer.tax_return.id.clone());
        if let Some(only_if) = &records.only_if
            && self.about(filer, only_if, holder.clone()) != Some(Value::Bool(true))
        {
            return next;
        }
        let found = filer.evaluation.below(&holder, scope);
        if let Some(blocked) = found.unfinished {
            self.block(blocked);
        }
        let mut items = found.items;
        if let Some(date) = &records.latest_first {
            items.sort_by_cached_key(|item| {
                std::cmp::Reverse(match self.about(filer, date, item.clone()) {
                    Some(Value::Date(date)) => Some((date.year(), date.month(), date.day())),
                    _ => None,
                })
            });
        }
        for item in items {
            if let Some(having) = &records.having {
                let mut rows = match &having.row {
                    Some(row) => self.picked(filer, &item, &having.amount, Some(row), None),
                    None => vec![item.clone()],
                };
                rows.retain(|row| {
                    let amount = self.about(filer, &having.amount, row.clone());
                    amount.is_some_and(|amount| !is_zero(&amount))
                });
                if rows.is_empty() {
                    continue;
                }
            }
            if (records.rest_by_hand || records.rest_not_needed) && next >= records.per_copy {
                next += 1;
                continue;
            }
            next += self.record(filer, records, &item, next);
        }
        next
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
            let mut rows = self.picked(filer, item, &line.fact, only, except);
            if let Some(with) = &line.only_one_with
                && rows.len() > 1
            {
                let mut some = Vec::new();
                for (at, row) in rows.iter().enumerate() {
                    let value = self.about(filer, with, row.clone());
                    if value.is_some_and(|value| !is_zero(&value)) {
                        some.push(at);
                    }
                }
                if some.len() <= 1 {
                    rows = vec![rows.swap_remove(some.first().copied().unwrap_or(0))];
                }
            }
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
            if line.first_copy && place(first).0 > 0 {
                continue;
            }
            // The second is only looked at if the first has something. Without it, nobody may be asked.
            let mut others = line.blank_unless.iter().chain(&line.and_unless);
            if others.any(|other| {
                (self.about(filer, other, item.clone())).is_none_or(|other| is_zero(&other))
            }) {
                continue;
            }
            let about = if line.whose {
                filer.evaluation.above(item, Scope::Person).ok().flatten()
            } else {
                Some(item.clone())
            };
            let Some(about) = about else {
                continue;
            };
            let value = if line.optional || line.whose {
                self.detail(filer, &line.fact, &about, line.may_be_blank)
            } else {
                self.about(filer, &line.fact, item.clone())
            };
            let Some(mut value) = value else {
                continue;
            };
            self.add_more(filer, line, &about, &mut value);
            for record in first..first + if line.again { taken } else { 1 } {
                let (copy, at) = place(record);
                let label = format!("{}, {}", name(record), line.label);
                match fields.get(at).filter(|field| !field.is_empty()) {
                    Some(field) if line.optional => {
                        self.put_detail(copy, &label, line, field, &value);
                    }
                    Some(field) => self.put(copy, &label, line, field, &value),
                    None => {}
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
        let put = line.write(value).map(|put| match (&line.field, put) {
            (_, Some(Put::Text(text)))
                if line.by_hand_if_long
                    && line
                        .longest
                        .is_some_and(|longest| text.chars().count() > longest) =>
            {
                self.too_long(label, line, &text);
                None
            }
            (Place::Spot { page, x, y }, Some(Put::Text(text))) => Some(Put::Drawn {
                page: *page,
                x: *x,
                y: *y,
                text,
            }),
            (_, put) => put,
        });
        match put {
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
        if let Some(says) = &self.says {
            return Ok((*value != Value::Bool(false)).then(|| Put::Text(says.clone())));
        }
        let text = match (self.format, value) {
            (Format::Dollars, Value::Money(amount)) => {
                if self.blank_if_zero && *amount == Money::ZERO {
                    return Ok(None);
                }
                let is_loss = *amount < Money::ZERO;
                let size = if is_loss {
                    Money::ZERO - *amount
                } else {
                    *amount
                }
                .to_string();
                let dollars = size.strip_suffix(".00").ok_or_else(|| {
                    format!("{amount} has cents, and the form takes whole dollars")
                })?;
                match (is_loss, self.loss) {
                    (false, _) | (true, Some(Loss::PrintedParentheses)) => dollars.to_owned(),
                    (true, Some(Loss::Parentheses)) => format!("({dollars})"),
                    (true, Some(Loss::Minus)) => format!("-{dollars}"),
                    (true, None) => {
                        return Err(format!("can't show the negative amount {amount} yet"));
                    }
                }
            }
            (
                Format::Text | Format::FirstAndMiddle | Format::Names | Format::Amounts,
                Value::Text(text),
            ) => plain(text),
            (Format::Text, Value::Count(count)) => count.to_string(),
            (Format::Text, Value::Rate(rate)) => rate.to_string(),
            (Format::Decimals, Value::Rate(rate)) => {
                let text = rate.to_string();
                let decimals = text.split_once('.').map_or("", |(_, decimals)| decimals);
                if decimals.len() > 3 {
                    return Err(format!("`{text}` has more than three decimals"));
                }
                format!("{decimals:0<3}")
            }
            (Format::ZeroIfNo, Value::Bool(false)) => "0".into(),
            (Format::ZeroIfNo, Value::Bool(true)) => {
                return Err("isn't zero, and this form can't show it yet".into());
            }
            (Format::Ssn, Value::Text(text)) => {
                let digits = digits(text, Some(9))?;
                let (area, rest) = digits.split_at(3);
                let (group, serial) = rest.split_at(2);
                format!("{area}-{group}-{serial}")
            }
            (Format::Zip5, Value::Text(text)) => {
                let digits = digits(text, None)?;
                match digits.len() {
                    5 | 9 => digits.split_at(5).0.into(),
                    _ => return Err("the answer needs 5 or 9 digits".into()),
                }
            }
            (Format::AreaCode, Value::Text(text)) => digits(text, Some(10))?.split_at(3).0.into(),
            (Format::PhoneAfterAreaCode, Value::Text(text)) => {
                let digits = digits(text, Some(10))?;
                let (exchange, line) = digits.split_at(3).1.split_at(3);
                format!("{exchange}-{line}")
            }
            (Format::Text, Value::Code(code)) => match &self.words {
                None => (*code).to_owned(),
                Some(words) => words
                    .get(*code)
                    .ok_or_else(|| format!("we don't know how to write `{code}` here"))?
                    .clone(),
            },
            (Format::Digits, Value::Text(text)) => {
                let words = self.words.as_ref();
                match words.and_then(|words| words.get(&text.trim().to_lowercase())) {
                    Some(word) => word.clone(),
                    None => digits(text, self.exactly)?,
                }
            }
            (Format::City, Value::Text(text)) => address(text)?.0,
            (Format::StateInAddress, Value::Text(text)) => address(text)?.1,
            (Format::ZipInAddress, Value::Text(text)) => address(text)?.2,
            (Format::Date, Value::Date(date)) => {
                format!("{:02}{:02}{:04}", date.month(), date.day(), date.year())
            }
            (Format::Check, value) => {
                let matches = match (&self.when, value) {
                    (None, _) if self.optional || self.blank_unless.is_some() => true,
                    (Some(Answer::YesNo(when)), Value::Bool(value)) => when == value,
                    (Some(Answer::Code(when)), Value::Code(value)) => when == value,
                    _ => return Err("the box is for another kind of answer".into()),
                };
                let mark = self.mark.clone().ok_or("the map doesn't name the box")?;
                return Ok(matches.then_some(Put::Check(mark)));
            }
            _ => return Err("the fact is of another kind".into()),
        };
        let text = match self.character {
            Some(at) => text
                .chars()
                .skip(at.saturating_sub(1))
                .take(self.characters.unwrap_or(1))
                .collect(),
            None => text,
        };
        let text = match &self.before {
            Some(before) => format!("{before}{text}"),
            None => text,
        };
        if let Some(longest) = self.longest
            && !self.by_hand_if_long
            && text.chars().count() > longest
        {
            return Err(format!(
                "`{text}` is longer than the {longest} characters that fit, so shorten it"
            ));
        }
        // The only line break that can be here is the one that `below` asks for.
        let letters = if self.below {
            text.replacen('\n', " ", 1)
        } else {
            text.clone()
        };
        to_latin_1(&letters)
            .map_err(|error| format!("`{text}`: {error}, so type it another way"))?;
        // A box that is blank on the paper is blank here.
        Ok((!text.is_empty()).then_some(match self.spacing {
            Some(apart) => Put::Spaced { text, apart },
            None => Put::Text(text),
        }))
    }
}

/// The digits of a number that people write with spaces and punctuation.
fn digits(text: &str, exactly: Option<usize>) -> Result<String, String> {
    let digits = text.replace(['-', ' ', '(', ')', '.'], "");
    if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        // This isn't repeated, because it can be a Social Security number.
        return Err("the answer isn't a number".into());
    }
    match exactly {
        Some(count) if digits.len() != count => Err(format!(
            "the answer needs {count} digits, but has {}",
            digits.len()
        )),
        _ => Ok(digits),
    }
}

/// The city, state and ZIP code in "City, ST 12345".
fn address(text: &str) -> Result<(String, String, String), String> {
    let parts = text.rsplit_once(',').and_then(|(city, rest)| {
        let mut rest = rest.split_whitespace();
        let (state, zip) = (rest.next()?, rest.next()?);
        let letters = state.len() == 2 && state.bytes().all(|byte| byte.is_ascii_alphabetic());
        let digits = zip.bytes().filter(u8::is_ascii_digit).count();
        let is_zip = matches!((zip.len(), digits), (5, 5) | (10, 9));
        (letters && is_zip && rest.next().is_none() && !city.trim().is_empty())
            .then(|| (plain(city.trim()), state.to_uppercase(), zip.to_owned()))
    });
    parts.ok_or_else(|| "write the address like “Albany, NY 12207”".into())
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
