//! Writes a saved return.

use super::json::{Json, Table};
use super::{FORMAT, layout};
use crate::engine::{Answers, FactRef, Ruleset, Scope, Subject, Value};

/// The file for a return. Reading it gives back the same answers.
pub fn write(answers: &Answers, ruleset: &Ruleset) -> Json {
    let ids = |ids: &[crate::engine::EntityId]| -> Json {
        let ids = ids.iter().map(|id| Json::from(id.as_str()));
        ids.collect::<Vec<_>>().into()
    };
    let mut household = Table::default();
    let returns = answers.returns().iter().map(|known| {
        let mut entry = Table::default()
            .with("id", known.id.as_str())
            .with("people", ids(&known.people))
            .with("dependents", ids(&known.dependents));
        contents(
            answers,
            ruleset,
            &Subject::Return(known.id.clone()),
            &mut entry,
        );
        Json::Table(entry)
    });
    household.push("returns", returns.collect::<Vec<_>>());
    let people = answers.subjects(Scope::Person);
    household.push("people", items(answers, ruleset, people));
    contents(answers, ruleset, &Subject::Household, &mut household);

    let mut file = Table::default()
        .with("format", FORMAT)
        .with("year", u32::from(ruleset.year()))
        .with("household", household);
    let results: Vec<_> = answers
        .facts()
        .filter(|fact| ruleset.is_worked_out(fact.key()))
        .filter_map(|fact| {
            let entry = Table::default()
                .with("fact", fact.key().as_str())
                .with("of", fact.subject().to_string())
                .with("value", write_value(answers.get(fact)?));
            Some(Json::Table(entry))
        })
        .collect();
    if !results.is_empty() {
        file.push("results", results);
    }
    file.into()
}

/// Adds the facts about something, and the lists inside it.
fn contents(answers: &Answers, ruleset: &Ruleset, about: &Subject, table: &mut Table) {
    for (name, info) in layout::fields(ruleset, about.scope()) {
        let fact = FactRef::about(&info, about.clone());
        if let Some(value) = fact.and_then(|fact| answers.get(&fact)) {
            table.push(name, write_value(value));
        }
    }
    for (name, list) in layout::lists(ruleset, about.scope()) {
        let mut entry = Table::default();
        let complete = ruleset.fact(list.complete);
        let complete = complete.and_then(|info| FactRef::about(info, about.clone()));
        if let Some(value) = complete.and_then(|fact| answers.get(&fact)) {
            entry.push("complete", write_value(value));
        }
        let mut inside = answers.subjects(list.scope);
        if let Subject::Item(holder) = about {
            inside.retain(|subject| match subject {
                Subject::Item(item) => item.ids().starts_with(holder.ids()),
                _ => false,
            });
        }
        entry.push("items", items(answers, ruleset, inside));
        table.push(name, entry);
    }
}

fn items(answers: &Answers, ruleset: &Ruleset, subjects: Vec<Subject>) -> Vec<Json> {
    let write = |subject: Subject| {
        let id = match &subject {
            Subject::Household => None,
            Subject::Return(id) | Subject::Person(id) | Subject::Dependent(id) => Some(id),
            Subject::Item(item) => item.ids().last(),
        };
        let mut entry = Table::default().with("id", id?.as_str());
        contents(answers, ruleset, &subject, &mut entry);
        Some(Json::Table(entry))
    };
    subjects.into_iter().filter_map(write).collect()
}

/// Amounts, rates and dates are text, so that no program reads them as floating point.
pub fn write_value(value: &Value) -> Json {
    match value {
        Value::Money(amount) => amount.to_string().into(),
        Value::Rate(rate) => rate.to_string().into(),
        Value::Date(date) => date.to_string().into(),
        Value::Bool(value) => (*value).into(),
        Value::Count(count) => (*count).into(),
        Value::Text(text) => text.as_str().into(),
        Value::Id(id) => id.as_str().into(),
        Value::Code(code) => (*code).into(),
    }
}
