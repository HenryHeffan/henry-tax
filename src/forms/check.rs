//! Checks a form map against the official PDF and the year's rules.

use std::collections::BTreeSet;

use super::form::Form;
use super::map::{Answer, Format, Line, Place};
use super::pdf::{self, FieldKind};
use super::place::{Placed, info};
use crate::engine::{FactInfo, Kind, Ruleset, Scope};

impl Form {
    /// Every mistake in the map. `blank` is the PDF, if there is one.
    pub fn problems(&self, blank: Option<&[u8]>, ruleset: &Ruleset) -> Vec<String> {
        let mut problems = Vec::new();
        let others = (self.map.lines.iter()).filter_map(|line| line.blank_unless.as_ref());
        for fact in self.unplaced().chain(&self.map.needed_if).chain(others) {
            if info(ruleset, fact).is_none_or(|info| info.scope != Scope::Return) {
                problems.push(format!("there is no fact `{fact}` about a return"));
            }
        }
        let Some(blank) = blank else {
            if self.map.needed_if.is_none() || self.map.by_hand.is_empty() {
                problems.push("a form without a PDF must say who needs it, and what to do".into());
            }
            if self.sha256.is_some() || !self.map.lines.is_empty() {
                problems.push("this form needs its PDF".into());
            }
            return problems;
        };
        // Refused if the hash is wrong, whatever is on it.
        let nothing = Placed {
            needed: Some(true),
            ..Placed::default()
        };
        problems.extend(self.fill(blank, &nothing, false).err());
        let fields = match pdf::fields(blank) {
            Ok(fields) => fields,
            Err(error) => return vec![error],
        };

        let mut filled = BTreeSet::new();
        for line in &self.map.lines {
            let mut problem = |what: String| problems.push(format!("line {}: {what}", line.label));
            if line.blank_unless.is_some() && matches!(line.field, Place::Rows(_)) {
                problem("rows can't use `blank_unless`".into());
            }
            match info(ruleset, &line.fact) {
                None => problem(format!("there is no fact `{}`", line.fact)),
                Some(info) => {
                    if !line.fits(info.kind, ruleset.year()) {
                        problem(format!("`{}` can't be written this way", line.fact));
                    }
                    if !line.reaches(info) {
                        problem(format!("doesn't say whose `{}` it is", line.fact));
                    }
                }
            }
            let names = match &line.field {
                Place::One(name) => std::slice::from_ref(name),
                Place::Rows(names) => names,
            };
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
                if !filled.insert((name, &line.mark)) {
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

impl Line {
    /// Whether every value of this kind can be written this way.
    fn fits(&self, kind: Kind, year: u16) -> bool {
        if (self.format == Format::Check) != (self.when.is_some() && self.mark.is_some()) {
            return false;
        }
        match (self.format, kind, &self.when) {
            (Format::Dollars, Kind::Money, _)
            | (Format::Text, Kind::Text, _)
            | (Format::Date, Kind::Date, _)
            | (Format::Check, Kind::Bool, Some(Answer::YesNo(_))) => true,
            (Format::Check, Kind::Code(codes), Some(Answer::Code(when))) => codes
                .iter()
                .any(|code| code.text == when && code.years.contain(year)),
            _ => false,
        }
    }

    fn reaches(&self, info: &FactInfo) -> bool {
        match (info.scope, &self.field, self.person) {
            (Scope::Person, Place::One(_), Some(person)) => (1..=2).contains(&person),
            (Scope::Household | Scope::Return, Place::One(_), None)
            | (Scope::Item(_), Place::Rows(_), None) => true,
            _ => false,
        }
    }
}
