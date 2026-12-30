//! What we have been told about one household.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use super::fact::{EntityId, Fact, FactKey, FactRef, ItemRef, ListKey, Scope, Subject};
use super::ruleset::Ruleset;
use super::value::{FactValue, Kind, Value};

/// A household's people, documents and answers.
///
/// Usually only world facts and choices are set. Setting a fact that a rule works out replaces the
/// rule, for a result worked out elsewhere, or a test of part of the graph.
#[derive(Clone, Debug, Default)]
pub struct Answers {
    values: BTreeMap<FactRef, Value>,
    people: Vec<EntityId>,
    dependents: Vec<EntityId>,
    items: Vec<ItemRef>,
    returns: Vec<TaxReturn>,
}

/// Who is on one return.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaxReturn {
    pub id: EntityId,
    /// One person, or both spouses on a joint return.
    pub people: Vec<EntityId>,
    pub dependents: Vec<EntityId>,
}

/// Something in the answers that can't be right for the year.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnswerProblem {
    RepeatedId(Subject),
    /// A fact about, or an item inside, something that isn't in the household.
    NoSuchSubject(Subject),
    UnknownFact(FactRef),
    /// The fact belongs to another kind of thing.
    WrongScope(FactRef),
    WrongKind(FactRef),
    /// A code that isn't used this year.
    CodeNotThisYear(FactRef, &'static str),
    /// A list that nobody declared.
    UnknownList(ListKey),
    /// Someone is on more than one return.
    OnTwoReturns(EntityId),
}

impl fmt::Display for AnswerProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RepeatedId(subject) => write!(f, "{subject} is listed twice"),
            Self::NoSuchSubject(subject) => write!(f, "{subject} isn't in the household"),
            Self::UnknownFact(fact) => write!(f, "there is no fact {}", fact.key()),
            Self::WrongScope(fact) => write!(f, "{fact} can't exist: that fact isn't about this"),
            Self::WrongKind(fact) => write!(f, "{fact} has the wrong kind of value"),
            Self::CodeNotThisYear(fact, code) => {
                write!(f, "{fact} is `{code}`, which isn't used this year")
            }
            Self::UnknownList(list) => write!(f, "there is no list {}", list.as_str()),
            Self::OnTwoReturns(id) => write!(f, "{} is on more than one return", id.as_str()),
        }
    }
}

impl Answers {
    pub fn add_person(&mut self, id: EntityId) {
        self.people.push(id);
    }

    pub fn add_dependent(&mut self, id: EntityId) {
        self.dependents.push(id);
    }

    pub fn add_item(&mut self, item: ItemRef) {
        self.items.push(item);
    }

    pub fn add_return(&mut self, tax_return: TaxReturn) {
        self.returns.push(tax_return);
    }

    /// Sets a fact, or changes it. False if the subject isn't the kind of thing `F` is about.
    #[must_use]
    pub fn set<F: Fact>(&mut self, subject: Subject, value: F::Value) -> bool {
        let Some(fact) = FactRef::new::<F>(subject) else {
            return false;
        };
        self.values.insert(fact, value.into_value());
        true
    }

    /// Sets a fact by name. `check` finds out whether it makes sense.
    pub fn set_value(&mut self, key: FactKey, subject: Subject, value: Value) {
        self.values.insert(FactRef::unchecked(key, subject), value);
    }

    /// Forgets an answer, and returns what it was.
    pub fn unset(&mut self, fact: &FactRef) -> Option<Value> {
        self.values.remove(fact)
    }

    pub fn get(&self, fact: &FactRef) -> Option<&Value> {
        self.values.get(fact)
    }

    pub fn facts(&self) -> impl Iterator<Item = &FactRef> {
        self.values.keys()
    }

    #[cfg(test)]
    pub(super) fn reverse_items(&mut self) {
        self.items.reverse();
    }

    /// Everything of this scope.
    pub fn subjects(&self, scope: Scope) -> Vec<Subject> {
        match scope {
            Scope::Household => vec![Subject::Household],
            Scope::Return => (self.returns.iter())
                .map(|known| Subject::Return(known.id.clone()))
                .collect(),
            Scope::Person => self.people.iter().cloned().map(Subject::Person).collect(),
            Scope::Dependent => (self.dependents.iter())
                .cloned()
                .map(Subject::Dependent)
                .collect(),
            Scope::Item(list) => (self.items.iter())
                .filter(|item| item.list() == list)
                .cloned()
                .map(Subject::Item)
                .collect(),
        }
    }

    pub fn returns(&self) -> &[TaxReturn] {
        &self.returns
    }

    pub(super) fn people(&self) -> &[EntityId] {
        &self.people
    }

    pub(super) fn dependents(&self) -> &[EntityId] {
        &self.dependents
    }

    pub(super) fn items(&self) -> &[ItemRef] {
        &self.items
    }

    /// The return with this id.
    pub(super) fn tax_return(&self, id: &EntityId) -> Option<&TaxReturn> {
        self.returns.iter().find(|known| known.id == *id)
    }

    /// The return that has this person or dependent on it.
    pub(super) fn return_of(&self, subject: &Subject) -> Option<&TaxReturn> {
        self.returns.iter().find(|known| match subject {
            Subject::Person(id) => known.people.contains(id),
            Subject::Dependent(id) => known.dependents.contains(id),
            _ => false,
        })
    }

    /// Everything that can't be right, so that nothing is ever ignored.
    pub fn check(&self, ruleset: &Ruleset) -> Vec<AnswerProblem> {
        let mut problems = Vec::new();
        let mut subjects = BTreeSet::from([Subject::Household]);
        let all = (self.people.iter().cloned().map(Subject::Person))
            .chain(self.dependents.iter().cloned().map(Subject::Dependent))
            .chain(
                self.returns
                    .iter()
                    .map(|known| Subject::Return(known.id.clone())),
            )
            .chain(self.items.iter().cloned().map(Subject::Item));
        for subject in all {
            if !subjects.insert(subject.clone()) {
                problems.push(AnswerProblem::RepeatedId(subject));
            }
        }

        let mut on_returns = BTreeSet::new();
        for known in &self.returns {
            let people = known.people.iter().cloned().map(Subject::Person);
            let dependents = known.dependents.iter().cloned().map(Subject::Dependent);
            for (id, subject) in
                (known.people.iter().chain(&known.dependents)).zip(people.chain(dependents))
            {
                if !subjects.contains(&subject) {
                    problems.push(AnswerProblem::NoSuchSubject(subject.clone()));
                }
                if !on_returns.insert(subject) {
                    problems.push(AnswerProblem::OnTwoReturns(id.clone()));
                }
            }
        }

        for item in &self.items {
            if ruleset.list(Scope::Item(item.list())).is_none() {
                problems.push(AnswerProblem::UnknownList(item.list()));
            }
            if let Some(parent) = item.parent().map(Subject::Item)
                && !subjects.contains(&parent)
            {
                problems.push(AnswerProblem::NoSuchSubject(parent));
            }
        }

        for (fact, value) in &self.values {
            if !subjects.contains(fact.subject()) {
                problems.push(AnswerProblem::NoSuchSubject(fact.subject().clone()));
            }
            problems.extend(check_value(ruleset, fact, value));
            // An item's owner must be someone.
            if let Some(list) = ruleset.list(fact.subject().scope())
                && list.belongs_to == Some(fact.key())
                && let Value::Id(owner) = value
                && !self.people.contains(owner)
            {
                problems.push(AnswerProblem::NoSuchSubject(Subject::Person(owner.clone())));
            }
        }
        problems
    }
}

fn check_value(ruleset: &Ruleset, fact: &FactRef, value: &Value) -> Option<AnswerProblem> {
    let Some(info) = ruleset.fact(fact.key()) else {
        return Some(AnswerProblem::UnknownFact(fact.clone()));
    };
    if info.scope != fact.subject().scope() {
        return Some(AnswerProblem::WrongScope(fact.clone()));
    }
    match (info.kind, value) {
        (Kind::Money, Value::Money(_))
        | (Kind::Rate, Value::Rate(_))
        | (Kind::Bool, Value::Bool(_))
        | (Kind::Count, Value::Count(_))
        | (Kind::Date, Value::Date(_))
        | (Kind::Text, Value::Text(_))
        | (Kind::Id, Value::Id(_)) => None,
        (Kind::Code(codes), Value::Code(code)) => {
            match codes.iter().find(|known| known.text == *code) {
                None => Some(AnswerProblem::WrongKind(fact.clone())),
                Some(known) if !known.years.contain(ruleset.year()) => {
                    Some(AnswerProblem::CodeNotThisYear(fact.clone(), code))
                }
                Some(_) => None,
            }
        }
        _ => Some(AnswerProblem::WrongKind(fact.clone())),
    }
}
