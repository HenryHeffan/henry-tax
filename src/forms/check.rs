//! Checks a form map against the official PDF and the year's rules.

use std::collections::BTreeMap;

use super::form::Form;
use super::map::{Answer, ByHand, Format, Having, Line, Place, Records, list_name};
use super::pdf::{self, FieldKind};
use super::place::{Placed, info};
use crate::engine::{FactInfo, Kind, ListKey, Ruleset, Scope};

impl Form {
    /// Every mistake in the map. `blank` is the PDF, if there is one.
    pub fn problems(&self, blank: Option<&[u8]>, ruleset: &Ruleset) -> Vec<String> {
        let mut problems = Vec::new();
        let others = (self.map.lines.iter())
            .flat_map(|line| line.blank_unless.iter().chain(&line.and_unless));
        for fact in self.unplaced().chain(&self.map.needed_if).chain(others) {
            if info(ruleset, fact).is_none_or(|info| info.scope != Scope::Return) {
                problems.push(format!("there is no fact `{fact}` about a return"));
            }
        }
        let Some(blank) = blank else {
            if self.map.needed_if.is_none() || self.map.by_hand.is_empty() {
                problems.push("a form without a PDF must say who needs it, and what to do".into());
            }
            if self.sha256.is_some() || self.map.has_lines() {
                problems.push("this form needs its PDF".into());
            }
            return problems;
        };
        // Refused if the hash is wrong, whatever is on it.
        let nothing = Placed {
            needed: Some(true),
            copies: vec![Vec::new()],
            ..Placed::default()
        };
        problems.extend(self.fill(blank, &nothing, false).err());
        let fields = match pdf::fields(blank) {
            Ok(fields) => fields,
            Err(error) => return vec![error],
        };

        let pages = pdf::pages(blank).unwrap_or(0);
        let records = &self.map.records;
        for records in records {
            problems.extend(records.problems(ruleset));
            let told = |by_hand: &ByHand| {
                by_hand.if_records_over == Some(records.per_copy)
                    && by_hand
                        .list
                        .as_ref()
                        .is_none_or(|list| *list == records.list)
            };
            if records.rest_by_hand && !self.map.by_hand.iter().any(told) {
                problems.push("`by_hand` must say what to do with the rest of the records".into());
            }
            if records.rest_by_hand && records.rest_not_needed {
                problems.push("the rest of the records is either needed or not".into());
            }
        }
        if records
            .windows(2)
            .any(|two| !two[1].own_records && two[0].per_copy != two[1].per_copy)
        {
            problems.push("the lists need the same number of records on a copy".into());
        }
        let mut by_hand = self.map.by_hand.iter();
        if records.is_empty() && by_hand.any(|by_hand| by_hand.if_records_over.is_some()) {
            problems.push("`if_records_over` needs records".into());
        }
        let on_form = self.map.lines.iter().map(|line| (line, None));
        let in_records = records.iter().flat_map(|records| {
            let list = Some(records.list.as_str());
            records.lines.iter().map(move |line| (line, list))
        });
        let mut filled = BTreeMap::new();
        for (line, list) in on_form.chain(in_records) {
            let mut problem = |what: String| problems.push(format!("line {}: {what}", line.label));
            if let Some(other) = &line.but_zero_beside {
                let decides = info(ruleset, other).is_some_and(|info| {
                    matches!(info.kind, Kind::Money | Kind::Bool) && info.scope == Scope::Return
                });
                if !decides || !line.blank_if_zero || line.optional {
                    problem(format!("`{other}` can't bring back a zero here"));
                }
            }
            if let Some(and) = &line.and {
                let text = info(ruleset, and);
                let same = text.zip(info(ruleset, &line.fact));
                if same.is_none_or(|(and, own)| (and.kind, and.scope) != (Kind::Text, own.scope)) {
                    problem(format!("`{and}` can't go after `{}`", line.fact));
                }
            }
            if line.and_unless.is_some() && line.blank_unless.is_none() {
                problem("`and_unless` only goes with `blank_unless`".into());
            }
            for other in line.blank_unless.iter().chain(&line.and_unless) {
                if matches!(line.field, Place::Rows(_))
                    && !info(ruleset, other)
                        .is_some_and(|info| list.is_some() && list_name(info.scope) == list)
                {
                    problem(format!("`{other}` isn't about the same record"));
                }
            }
            match info(ruleset, &line.fact) {
                None => problem(format!("there is no fact `{}`", line.fact)),
                Some(info) => {
                    if !line.fits(info.kind, ruleset.year()) {
                        problem(format!("`{}` can't be written this way", line.fact));
                    }
                    if !line.reaches(info, list) {
                        problem(format!("doesn't say whose `{}` it is", line.fact));
                    }
                }
            }
            let names: Vec<&String> = match &line.field {
                Place::One(name) => vec![name],
                Place::Rows(names) => names.iter().filter(|name| !name.is_empty()).collect(),
                Place::RowsInRecords(names) => {
                    let names = names.iter().flatten();
                    names.filter(|name| !name.is_empty()).collect()
                }
                Place::Spot { page, .. } => {
                    // One more page can be added at the end.
                    if !(1..=pages + 1).contains(page) || line.format == Format::Check {
                        problem("there is no such place on the PDF".into());
                    }
                    Vec::new()
                }
            };
            let only = line.only.iter().filter(|_| list.is_none());
            for only in only {
                let known = info(ruleset, &only.fact);
                let known = known.is_some_and(|info| match info.kind {
                    Kind::Code(codes) => only
                        .codes
                        .iter()
                        .all(|code| codes.iter().any(|known| known.text == code)),
                    _ => false,
                });
                if !known {
                    problem(format!("`{}` doesn't have these codes", only.fact));
                }
            }
            if line.character == Some(0) {
                problem("characters are counted from 1".into());
            }
            if line.characters.is_some() && line.character.is_none() {
                problem("`characters` only goes with `character`".into());
            }
            for part in &line.parts {
                let amount = info(ruleset, &part.fact);
                if amount.is_none_or(|info| info.kind != Kind::Money || info.scope != Scope::Return)
                {
                    problem(format!("there is no amount `{}`", part.fact));
                }
            }
            for name in names {
                match fields.get(name).map(|field| &field.kind) {
                    None => problem(format!("the PDF has no field `{name}`")),
                    Some(FieldKind::Text { .. }) if line.format != Format::Check => {}
                    Some(FieldKind::Boxes(boxes)) if line.format == Format::Check => {
                        let named = |name: &&String| Some(*name) == line.mark.as_ref();
                        let count = boxes.iter().filter(named).count();
                        if count != 1 {
                            problem(format!("`{name}` has {count} boxes with that name"));
                        }
                    }
                    Some(_) => problem(format!("`{name}` is another kind of field")),
                }
                // Two lists share the records, but never one record.
                let before = filled.insert((name, &line.mark), list);
                if before.is_some_and(|before| before.is_none() || before == list) {
                    problem(format!("another line also fills `{name}`"));
                }
            }
        }
        problems
    }

    fn unplaced(&self) -> impl Iterator<Item = &String> {
        self.map.unplaced.iter().map(|unplaced| &unplaced.fact)
    }
}

/// Amounts that a rule works out but that none of the agency's forms shows are easy to miss. `forms`
/// are all of them for the year.
pub fn unshown(forms: &[Form], ruleset: &Ruleset) -> Vec<String> {
    let mut problems = Vec::new();
    let amounts = ruleset.facts().filter(|info| {
        info.kind == Kind::Money && info.scope == Scope::Return && ruleset.rule(info.key).is_some()
    });
    for info in amounts {
        let fact = info.key.as_str();
        let own = |form: &&Form| form.agency() == info.key.namespace();
        let mut lines = (forms.iter().filter(own)).flat_map(|form| &form.map.lines);
        let shown = lines.any(|line| line.fact == fact);
        let unplaced = (forms.iter().filter(own))
            .flat_map(|form| &form.map.unplaced)
            .filter(|unplaced| unplaced.fact == fact);
        if !shown && unplaced.clone().next().is_none() {
            problems.push(format!("`{fact}` needs a line, or an entry in `unplaced`"));
        }
        if shown && unplaced.clone().any(|unplaced| !unplaced.must_be_zero) {
            problems.push(format!("`{fact}` has a line, so it isn't `unplaced`"));
        }
    }
    problems
}

impl Records {
    fn problems(&self, ruleset: &Ruleset) -> Vec<String> {
        let mut problems = Vec::new();
        for line in &self.lines {
            let mut problem = |what: &str| problems.push(format!("line {}: {what}", line.label));
            let (records, same_size) = match &line.field {
                Place::One(_) | Place::Spot { .. } => (0, true),
                Place::Rows(fields) => (fields.len(), true),
                Place::RowsInRecords(fields) => {
                    let mut sizes = fields.iter().map(Vec::len);
                    let first = sizes.next();
                    (fields.len(), sizes.all(|size| Some(size) == first))
                }
            };
            if records != self.per_copy || !same_size {
                problem("needs the same fields in each record");
            }
            let in_rows = matches!(line.field, Place::RowsInRecords(_));
            let for_rows = line.goes_on
                || line.only_one_with.is_some()
                || line.only.is_some()
                || line.except.is_some();
            if (for_rows && !in_rows) || ((line.again || line.first_copy) && in_rows) {
                problem("mixes what is for rows and what isn't");
            }
        }
        let lines = self.lines.iter().flat_map(|line| {
            let picks = [&line.only, &line.except].into_iter().flatten();
            // A row can only be picked by its own code.
            let own = info(ruleset, &line.fact).map(|info| info.scope);
            picks.map(move |pick| (pick, own))
        });
        let having = self.having.iter().filter_map(|having| {
            let own = info(ruleset, &having.amount).map(|info| info.scope);
            Some((having.row.as_ref()?, own))
        });
        for (pick, scope) in lines.chain(having) {
            let found = info(ruleset, &pick.fact);
            let right = found.is_some_and(|info| {
                let known = |code: &String| match info.kind {
                    Kind::Code(codes) => codes.iter().any(|known| known.text == code),
                    _ => false,
                };
                scope.is_none_or(|scope| info.scope == scope)
                    && matches!(info.scope, Scope::Item(key) if is_in(key, &self.list))
                    && pick.codes.iter().all(known)
            });
            if !right {
                problems.push(format!("`{}` can't pick rows with these codes", pick.fact));
            }
        }
        if let Some(Having { row, amount }) = &self.having {
            let right = info(ruleset, amount).is_some_and(|info| {
                let own = list_name(info.scope) == Some(self.list.as_str());
                match info.kind {
                    Kind::Money => row.is_some() || own,
                    Kind::Bool => row.is_none() && own,
                    _ => false,
                }
            });
            if !right {
                problems.push(format!("there is no amount `{amount}`"));
            }
        }
        if let Some(only_if) = &self.only_if {
            let right = info(ruleset, only_if)
                .is_some_and(|info| info.kind == Kind::Bool && info.scope == Scope::Return);
            if !right {
                problems.push(format!("there is no question `{only_if}` about the return"));
            }
        }
        for unplaced in &self.unplaced {
            let scope = info(ruleset, &unplaced.fact).map(|info| info.scope);
            if scope.and_then(list_name) != Some(self.list.as_str()) {
                problems.push(format!("there is no fact `{}` in this list", unplaced.fact));
            }
        }
        problems
    }
}

/// Whether a list is directly inside each item of another.
fn is_in(inner: ListKey, outer: &str) -> bool {
    (inner.parent()).is_some_and(|parent| parent.as_str() == outer)
}

impl Line {
    /// Whether every value of this kind can be written this way.
    fn fits(&self, kind: Kind, year: u16) -> bool {
        if (self.format == Format::Check)
            != (self.mark.is_some()
                && (self.when.is_some() || self.optional || self.blank_unless.is_some()))
        {
            return false;
        }
        if self.format == Format::Amounts {
            return !self.parts.is_empty();
        }
        if self.says.is_some() {
            return self.format == Format::Text;
        }
        match (self.format, kind, &self.when) {
            (Format::Dollars, Kind::Money, _)
            | (
                Format::Text
                | Format::Digits
                | Format::Ssn
                | Format::FirstAndMiddle
                | Format::Names
                | Format::AreaCode
                | Format::Zip5
                | Format::City
                | Format::StateInAddress
                | Format::ZipInAddress
                | Format::PhoneAfterAreaCode,
                Kind::Text,
                _,
            )
            | (Format::Text, Kind::Count | Kind::Rate, _)
            | (Format::Decimals, Kind::Rate, _)
            | (Format::ZeroIfNo, Kind::Bool, _)
            | (Format::Date, Kind::Date, _)
            | (Format::Check, Kind::Bool, Some(Answer::YesNo(_)))
            | (Format::Check, _, None) => true,
            // A code without a word can't be written, and then the form can't be final.
            (Format::Text, Kind::Code(codes), _) => (self.words.iter())
                .flat_map(BTreeMap::keys)
                .all(|word| codes.iter().any(|code| code.text == word)),
            (Format::Check, Kind::Code(codes), Some(Answer::Code(when))) => codes
                .iter()
                .any(|code| code.text == when && code.years.contain(year)),
            _ => false,
        }
    }

    /// Whether the line says whose fact it is. `list` is the one that has the records it is in.
    fn reaches(&self, info: &FactInfo, list: Option<&str>) -> bool {
        if let Some(list) = list {
            return match (info.scope, &self.field) {
                (Scope::Person, Place::Rows(_)) => {
                    self.whose != (list_name(Scope::Person) == Some(list))
                }
                (scope @ (Scope::Item(_) | Scope::Dependent), Place::Rows(_)) => {
                    list_name(scope) == Some(list)
                }
                (Scope::Item(key), Place::RowsInRecords(_)) => is_in(key, list),
                _ => false,
            };
        }
        match (info.scope, &self.field, self.person) {
            (Scope::Return, Place::Spot { .. }, None) => true,
            (Scope::Person, Place::Spot { .. }, None) => self.format == Format::Names,
            (Scope::Person, Place::Spot { .. }, Some(person)) => (1..=2).contains(&person),
            (Scope::Person, Place::One(_), Some(person)) => (1..=2).contains(&person),
            // Everyone's name, together.
            (Scope::Person, Place::One(_), None) => self.format == Format::Names,
            (Scope::Household | Scope::Return, Place::One(_), None)
            | (Scope::Item(_), Place::Rows(_), None) => true,
            _ => false,
        }
    }
}
