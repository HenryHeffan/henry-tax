//! Reads a saved return, and reports everything wrong with it at once.

use std::fmt;

use super::json::{Json, Table};
use super::{FORMAT, layout};
use crate::engine::{
    Answers, EntityId, FactInfo, FactRef, ItemRef, Kind, ListInfo, Ruleset, Scope, Subject,
    TaxReturn, Value,
};

/// A return that was read, with its year.
#[derive(Clone, Debug)]
pub struct Saved {
    pub year: u16,
    pub answers: Answers,
}

/// Something wrong with the file, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// Such as `household.w2s/w1.wages`. Empty for the whole file.
    pub at: String,
    pub what: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.at.is_empty() {
            f.write_str(&self.what)
        } else {
            write!(f, "{}: {}", self.at, self.what)
        }
    }
}

/// Reads a saved return. `ruleset` finds the rules for the year in the file, or says why it can't.
pub fn read(
    text: &str,
    ruleset: impl FnOnce(u16) -> Result<Ruleset, String>,
) -> Result<(Saved, Ruleset), Vec<Problem>> {
    let whole = |what: String| {
        vec![Problem {
            at: String::new(),
            what,
        }]
    };
    let mut table = match Json::parse(text) {
        Ok(Json::Table(table)) => table,
        Ok(_) => return Err(whole("must be an object".into())),
        Err(error) => return Err(whole(error)),
    };
    let year = Reader::start(&mut table)?;
    let ruleset = ruleset(year).map_err(whole)?;
    let mut reader = Reader::new(&ruleset);
    let answers = reader.answers(&mut table);
    reader.nothing_left(&table, "");
    let problems = reader.finish();
    if problems.is_empty() {
        Ok((Saved { year, answers }, ruleset))
    } else {
        Err(problems)
    }
}

/// Reads the parts of a file, and collects what is wrong.
pub struct Reader<'a> {
    ruleset: &'a Ruleset,
    problems: Vec<Problem>,
}

impl<'a> Reader<'a> {
    pub fn new(ruleset: &'a Ruleset) -> Self {
        Self {
            ruleset,
            problems: Vec::new(),
        }
    }

    /// Takes the format and year, which decide how everything else is read.
    pub fn start(table: &mut Table) -> Result<u16, Vec<Problem>> {
        let problem = |at: &str, what: String| {
            Err(vec![Problem {
                at: at.into(),
                what,
            }])
        };
        match table.take("format") {
            Some(Json::Whole(format)) if format == i64::from(FORMAT) => {}
            Some(Json::Whole(format)) => {
                return problem("format", format!("this program can't read format {format}"));
            }
            _ => return problem("format", format!("must be {FORMAT}")),
        }
        match table.take("year") {
            Some(Json::Whole(year)) => match u16::try_from(year) {
                Ok(year) => Ok(year),
                Err(_) => problem("year", "isn't a year".into()),
            },
            _ => problem("year", "must be a year, without quotes".into()),
        }
    }

    pub fn problem(&mut self, at: impl Into<String>, what: impl Into<String>) {
        self.problems.push(Problem {
            at: at.into(),
            what: what.into(),
        });
    }

    pub fn finish(self) -> Vec<Problem> {
        self.problems
    }

    /// Reports every entry that wasn't taken, so that a typing mistake is never ignored.
    pub fn nothing_left(&mut self, table: &Table, at: &str) {
        for (name, _) in &table.0 {
            self.problem(join(at, name), "there is nothing with this name");
        }
    }

    /// Takes `household` and `results`, and checks that they make sense together.
    pub fn answers(&mut self, table: &mut Table) -> Answers {
        let mut answers = Answers::default();
        match table.take("household") {
            Some(Json::Table(household)) => self.household(household, &mut answers),
            _ => self.problem("household", "must be an object"),
        }
        for (at, mut entry) in self.optional_tables(table, "results") {
            let Some(fact) = self.fact_ref(&mut entry, &at, None) else {
                continue;
            };
            if !self.ruleset.is_worked_out(fact.key()) {
                self.problem(&at, "this is an answer, so it belongs in `household`");
            }
            if entry.get("value").is_none() {
                self.problem(&at, "needs a `value`");
            }
            if answers.get(&fact).is_some() {
                self.problem(&at, format!("{fact} is here twice"));
            }
            if let Some(value) = self.value_of(&mut entry, &at, &fact) {
                answers.set_value(fact.key(), fact.subject().clone(), value);
            }
            self.nothing_left(&entry, &at);
        }
        // Mistakes in the shape would only be repeated here in other words.
        if self.problems.is_empty() {
            for problem in answers.check(self.ruleset) {
                self.problem("household", problem.to_string());
            }
        }
        answers
    }

    fn household(&mut self, mut table: Table, answers: &mut Answers) {
        let at = "household";
        for (at, mut entry) in self.tables(&mut table, at, "returns") {
            let Some(id) = self.id(&mut entry, &at) else {
                continue;
            };
            let at = join_id(&at, &id);
            let people = self.ids(&mut entry, &at, "people");
            let dependents = self.ids(&mut entry, &at, "dependents");
            self.contents(entry, &at, &Subject::Return(id.clone()), answers);
            answers.add_return(TaxReturn {
                id,
                people,
                dependents,
            });
        }
        for (at, mut entry) in self.tables(&mut table, at, "people") {
            if let Some(id) = self.id(&mut entry, &at) {
                answers.add_person(id.clone());
                self.contents(entry, &join_id(&at, &id), &Subject::Person(id), answers);
            }
        }
        self.contents(table, at, &Subject::Household, answers);
    }

    /// Reads the facts about something and the lists inside it, which must be all there is.
    fn contents(&mut self, mut table: Table, at: &str, about: &Subject, answers: &mut Answers) {
        for (name, list) in layout::lists(self.ruleset, about.scope()) {
            if let Some(json) = table.take(name) {
                self.list(json, &join(at, name), list, about, answers);
            }
        }
        for (name, info) in layout::fields(self.ruleset, about.scope()) {
            if let Some(json) = table.take(name) {
                match self.value(&json, &info) {
                    Ok(value) => answers.set_value(info.key, about.clone(), value),
                    Err(what) => self.problem(join(at, name), what),
                }
            }
        }
        self.nothing_left(&table, at);
    }

    fn list(
        &mut self,
        json: Json,
        at: &str,
        list: ListInfo,
        holder: &Subject,
        answers: &mut Answers,
    ) {
        let Json::Table(mut table) = json else {
            self.problem(at, "must be an object with `complete` and `items`");
            return;
        };
        match table.take("complete") {
            None => {}
            Some(Json::Bool(complete)) => {
                answers.set_value(list.complete, holder.clone(), Value::Bool(complete));
            }
            Some(_) => self.problem(join(at, "complete"), "must be true or false"),
        }
        for (_, mut entry) in self.tables(&mut table, at, "items") {
            let Some(id) = self.id(&mut entry, at) else {
                continue;
            };
            let at = join_id(at, &id);
            let subject = match list.scope {
                Scope::Item(key) => {
                    let mut ids = match holder {
                        Subject::Item(holder) => holder.ids().to_vec(),
                        _ => Vec::new(),
                    };
                    ids.push(id);
                    let Some(item) = ItemRef::new(key, ids) else {
                        self.problem(at, "is in the wrong list");
                        continue;
                    };
                    answers.add_item(item.clone());
                    Subject::Item(item)
                }
                _ => {
                    answers.add_dependent(id.clone());
                    Subject::Dependent(id)
                }
            };
            self.contents(entry, &at, &subject, answers);
        }
        self.nothing_left(&table, at);
    }

    /// Takes a list of objects, each with where it is. The list must be there.
    fn tables(&mut self, table: &mut Table, at: &str, name: &str) -> Vec<(String, Table)> {
        let at = join(at, name);
        let Some(Json::List(list)) = table.take(name) else {
            self.problem(at, "must be a list, even if it is empty");
            return Vec::new();
        };
        let mut tables = Vec::new();
        for item in list {
            match item {
                Json::Table(item) => tables.push((at.clone(), item)),
                _ => self.problem(&at, "every item must be an object"),
            }
        }
        tables
    }

    /// The same, for a list that can be left out. Each place is numbered from 1.
    pub fn optional_tables(&mut self, table: &mut Table, name: &str) -> Vec<(String, Table)> {
        if table.get(name).is_none() {
            return Vec::new();
        }
        let tables = self.tables(table, "", name).into_iter().zip(1..);
        tables
            .map(|((at, item), number)| (format!("{at}[{number}]"), item))
            .collect()
    }

    fn id(&mut self, table: &mut Table, at: &str) -> Option<EntityId> {
        let id = match table.take("id") {
            Some(Json::Text(id)) => EntityId::new(id),
            _ => None,
        };
        if id.is_none() {
            self.problem(
                at,
                "every item needs an `id`: text with no spaces or slashes",
            );
        }
        id
    }

    fn ids(&mut self, table: &mut Table, at: &str, name: &str) -> Vec<EntityId> {
        let list = match table.take(name) {
            Some(Json::List(list)) => list,
            _ => {
                self.problem(join(at, name), "must be a list of ids, even if it is empty");
                return Vec::new();
            }
        };
        let read = |json| match json {
            Json::Text(id) => EntityId::new(id),
            _ => None,
        };
        let ids: Vec<_> = list.iter().cloned().filter_map(read).collect();
        if ids.len() != list.len() {
            self.problem(join(at, name), "every item must be an id");
        }
        ids
    }

    /// Takes `fact` and `of`. Without `of`, it is about the household or `only_return`.
    pub fn fact_ref(
        &mut self,
        table: &mut Table,
        at: &str,
        only_return: Option<&EntityId>,
    ) -> Option<FactRef> {
        let ruleset = self.ruleset;
        let Some(Json::Text(name)) = table.take("fact") else {
            self.problem(at, "needs a `fact`");
            return None;
        };
        let Some(info) = ruleset.facts().find(|fact| fact.key.as_str() == name) else {
            self.problem(at, format!("there is no fact `{name}`"));
            return None;
        };
        let subject = match (table.take("of"), info.scope, only_return) {
            (Some(Json::Text(of)), _, _) => ruleset.subject(&of),
            (None, Scope::Household, _) => Some(Subject::Household),
            (None, Scope::Return, Some(id)) => Some(Subject::Return(id.clone())),
            _ => None,
        };
        let fact = subject.and_then(|subject| FactRef::about(info, subject));
        if fact.is_none() {
            let example = match info.scope {
                Scope::Household => "household",
                Scope::Return => "return/r1",
                Scope::Person => "person/p1",
                Scope::Dependent => "dependent/d1",
                Scope::Item(list) => &format!("{}/...", list.as_str()),
            };
            self.problem(
                at,
                format!("needs an `of` that fits `{name}`, such as `{example}`"),
            );
        }
        fact
    }

    /// Takes `value`, for this fact.
    pub fn value_of(&mut self, table: &mut Table, at: &str, fact: &FactRef) -> Option<Value> {
        let info = *self.ruleset.fact(fact.key())?;
        let json = table.take("value")?;
        match self.value(&json, &info) {
            Ok(value) => Some(value),
            Err(what) => {
                self.problem(at, what);
                None
            }
        }
    }

    fn value(&self, json: &Json, info: &FactInfo) -> Result<Value, String> {
        let year = self.ruleset.year();
        match (info.kind, json) {
            // Only paper can be blank. Anything else is a question nobody has answered.
            (kind, Json::Null) => match (kind.blank(), layout::paper(info, year)) {
                (Some(blank), Some(_)) => Ok(blank),
                _ => Err("can't be blank. Leave it out if nobody has answered it".into()),
            },
            (Kind::Money, Json::Text(text)) => {
                let amount = text.parse().map(Value::Money);
                amount.map_err(|error| format!("`{text}` is {error}"))
            }
            (Kind::Rate, Json::Text(text)) => {
                let rate = text.parse().map(Value::Rate);
                rate.map_err(|error| format!("`{text}` is {error}"))
            }
            (Kind::Date, Json::Text(text)) => {
                let date = text.parse().map(Value::Date);
                date.map_err(|error| format!("`{text}` is {error}"))
            }
            (Kind::Bool, Json::Bool(value)) => Ok(Value::Bool(*value)),
            (Kind::Count, Json::Whole(count)) => {
                let count = u32::try_from(*count).map(Value::Count);
                count.map_err(|_| "must be zero or more, and not huge".into())
            }
            (Kind::Text, Json::Text(text)) => Ok(Value::Text(text.clone())),
            (Kind::Id, Json::Text(text)) => EntityId::new(text.as_str())
                .map(Value::Id)
                .ok_or_else(|| "must be an id".into()),
            (Kind::Code(codes), Json::Text(text)) => codes
                .iter()
                .find(|code| code.text == text)
                .map(|code| Value::Code(code.text))
                .ok_or_else(|| format!("`{text}` isn't one of the choices")),
            (kind, _) => Err(format!("must be {}", describe(kind))),
        }
    }
}

fn describe(kind: Kind) -> &'static str {
    match kind {
        Kind::Money => "an amount in quotes, such as \"1234.50\"",
        Kind::Rate => "a decimal in quotes, such as \"0.0765\"",
        Kind::Date => "a date, such as \"1990-04-12\"",
        Kind::Bool => "true or false",
        Kind::Count => "a whole number, without quotes",
        Kind::Text => "text",
        Kind::Id => "an id",
        Kind::Code(_) => "one of the choices, in quotes",
    }
}

fn join(at: &str, name: &str) -> String {
    if at.is_empty() {
        name.to_owned()
    } else {
        format!("{at}.{name}")
    }
}

fn join_id(at: &str, id: &EntityId) -> String {
    format!("{at}/{}", id.as_str())
}
