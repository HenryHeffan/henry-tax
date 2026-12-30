//! Where each fact goes in a saved return.

use crate::engine::{FactInfo, ListInfo, Ruleset, Scope};

/// Facts that a person or document tells us about something of this scope, with their names in
/// the file. "That's all of them" facts are left out, because they go beside the list.
pub fn fields(ruleset: &Ruleset, scope: Scope) -> Vec<(&'static str, FactInfo)> {
    let complete = |fact: &FactInfo| ruleset.lists().iter().any(|l| l.complete == fact.key);
    ruleset
        .facts()
        .filter(|fact| fact.scope == scope)
        .filter(|fact| !ruleset.is_worked_out(fact.key) && !complete(fact))
        .map(|fact| (name(fact), *fact))
        .collect()
}

/// `facts.w2s.states.wages` is `wages` in a row of `states`, and `facts.person.birth_date` is
/// `birth_date` in a person.
fn name(fact: &FactInfo) -> &'static str {
    let (_, name) = split(fact.key.as_str());
    let holder = match fact.scope {
        Scope::Household | Scope::Return => return name,
        Scope::Person => "person",
        Scope::Dependent => "dependent",
        Scope::Item(list) => list.as_str(),
    };
    let inside = name.strip_prefix(holder);
    inside
        .and_then(|rest| rest.strip_prefix('.'))
        .unwrap_or(name)
}

fn split(key: &'static str) -> (&'static str, &'static str) {
    key.split_once('.').unwrap_or(("", key))
}

/// The lists directly inside something of this scope, with their names in the file.
pub fn lists(ruleset: &Ruleset, scope: Scope) -> Vec<(&'static str, ListInfo)> {
    let mut found = Vec::new();
    for list in ruleset.lists() {
        let name = match list.scope {
            Scope::Dependent if scope == Scope::Household => "dependents",
            Scope::Item(key) => {
                let holder = key.parent().map_or(Scope::Household, Scope::Item);
                if holder != scope {
                    continue;
                }
                let name = key.as_str();
                name.rsplit_once('.').map_or(name, |(_, name)| name)
            }
            _ => continue,
        };
        found.push((name, *list));
    }
    found
}

/// The box or line a fact is copied from this year.
pub fn paper(fact: &FactInfo, year: u16) -> Option<&'static str> {
    let (_, label) = fact.paper.iter().find(|(years, _)| years.contain(year))?;
    Some(label)
}
