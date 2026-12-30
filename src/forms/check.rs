//! Checks a form map against the official PDF and the year's rules.

use std::collections::BTreeSet;

use super::map::{Answer, Format, Line, Place, info};
use super::pdf::{self, FieldKind};
use super::{Form, Placed};
use crate::engine::{FactInfo, Kind, Ruleset, Scope};

impl Form {
    /// Every mistake in the map.
    pub fn problems(&self, blank: &[u8], ruleset: &Ruleset) -> Vec<String> {
        let mut problems = Vec::new();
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

        let placed = self.map.lines.iter().map(|line| &line.fact);
        let unplaced = self.map.unplaced.iter().map(|unplaced| &unplaced.fact);
        let known: BTreeSet<&String> = placed.chain(unplaced.clone()).collect();
        for fact in unplaced.chain(&self.map.needed_if) {
            if info(ruleset, fact).is_none_or(|info| info.scope != Scope::Return) {
                problems.push(format!("there is no fact `{fact}` about a return"));
            }
        }
        // An amount that a rule works out but the form doesn't show is easy to miss.
        let agency = self.path.split('/').next();
        let amounts = ruleset.facts().filter(|info| {
            Some(info.key.namespace()) == agency
                && info.kind == Kind::Money
                && info.scope == Scope::Return
                && ruleset.rule(info.key).is_some()
        });
        for info in amounts {
            if !known.contains(&info.key.as_str().to_owned()) {
                let fact = info.key;
                problems.push(format!("`{fact}` needs a line, or an entry in `unplaced`"));
            }
        }
        problems
    }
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
