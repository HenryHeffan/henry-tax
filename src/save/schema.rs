//! Describes the format for one year as a JSON Schema, for people and programs that write it.

use super::json::{Json, Table};
use super::{FORMAT, layout};
use crate::engine::{FactInfo, Kind, Ruleset, Scope};

/// The schema at <https://json-schema.org/draft/2020-12/schema>. The reader checks more than a
/// schema can say, such as whether ids match.
pub fn schema(ruleset: &Ruleset) -> Json {
    let year = u32::from(ruleset.year());
    let mut household = Table::default();
    let ids = |about: &str| list_of(id(about));
    let mut tax_return = Table::default()
        .with("id", id("An id you choose, such as r1."))
        .with(
            "people",
            ids("The id of one filer, or of each spouse on a joint return."),
        )
        .with(
            "dependents",
            ids("The id of a dependent claimed on this return."),
        );
    contents(ruleset, Scope::Return, &mut tax_return);
    let required = ["id", "people", "dependents"];
    household.push("returns", list_of(object(tax_return, &required)));
    household.push("people", list_of(item(ruleset, Scope::Person)));
    contents(ruleset, Scope::Household, &mut household);

    let result = Table::default()
        .with("fact", described("string", "The fact's name."))
        .with(
            "of",
            described("string", "What it is about, such as return/r1."),
        )
        .with("value", Table::default().with("description", "The value."));
    let results = list_of(object(result, &["fact", "of", "value"]));
    let top = Table::default()
        .with("format", Table::default().with("const", FORMAT))
        .with("year", Table::default().with("const", year))
        .with("household", object(household, &["returns", "people"]))
        .with(
            "results",
            results.with("description", "Results worked out elsewhere."),
        );
    Table::default()
        .with("$schema", "https://json-schema.org/draft/2020-12/schema")
        .with("title", format!("A henry-tax return for {year}"))
        .with(
            "description",
            "Leave out anything nobody has answered. It will be reported as missing.",
        )
        .with_all(object(top, &["format", "year", "household"]))
        .into()
}

impl Table {
    fn with_all(mut self, other: Self) -> Self {
        self.0.extend(other.0);
        self
    }
}

fn contents(ruleset: &Ruleset, scope: Scope, properties: &mut Table) {
    for (name, fact) in layout::fields(ruleset, scope) {
        properties.push(name, value(&fact, ruleset.year()));
    }
    for (name, list) in layout::lists(ruleset, scope) {
        let complete = "Whether everything is listed. Leave it out until you know.";
        let list = Table::default()
            .with("complete", described("boolean", complete))
            .with("items", list_of(item(ruleset, list.scope)));
        properties.push(name, object(list, &["items"]));
    }
}

fn item(ruleset: &Ruleset, scope: Scope) -> Table {
    let mut properties = Table::default().with("id", id("An id you choose, never reused."));
    contents(ruleset, scope, &mut properties);
    object(properties, &["id"])
}

fn value(fact: &FactInfo, year: u16) -> Table {
    let paper = layout::paper(fact, year);
    let blank = paper.is_some() && fact.kind.blank().is_some();
    let kind = match fact.kind {
        Kind::Bool => "boolean",
        Kind::Count => "integer",
        _ => "string",
    };
    let mut schema = Table::default();
    if blank {
        schema.push("type", vec![kind.into(), "null".into()]);
    } else {
        schema.push("type", kind);
    }
    let mut about = fact.about.to_owned();
    if let Some(paper) = paper {
        about = format!("{about} Box {paper}.");
    }
    if blank {
        about.push_str(" null means blank on the paper.");
    }
    schema.push("description", about);
    match fact.kind {
        Kind::Money => schema.push("pattern", r"^-?[0-9]{1,12}(\.[0-9]{1,2})?$"),
        Kind::Rate => schema.push("pattern", r"^-?[0-9]{1,12}(\.[0-9]{1,9})?$"),
        Kind::Date => schema.push("format", "date"),
        Kind::Count => schema = schema.with("minimum", 0).with("maximum", u32::MAX),
        Kind::Id => schema.push("pattern", ID),
        Kind::Code(codes) => {
            let codes = codes.iter().filter(|code| code.years.contain(year));
            schema.push(
                "enum",
                codes.map(|code| code.text.into()).collect::<Vec<_>>(),
            );
        }
        Kind::Bool | Kind::Text => {}
    }
    schema
}

/// Text with no spaces or slashes.
const ID: &str = r"^[^\s/]+$";

fn id(about: &str) -> Table {
    described("string", about).with("pattern", ID)
}

fn described(kind: &str, about: &str) -> Table {
    Table::default()
        .with("type", kind)
        .with("description", about)
}

fn list_of(items: Table) -> Table {
    Table::default().with("type", "array").with("items", items)
}

fn object(properties: Table, required: &[&str]) -> Table {
    let required: Vec<Json> = required.iter().map(|name| (*name).into()).collect();
    Table::default()
        .with("type", "object")
        .with("additionalProperties", false)
        .with("required", required)
        .with("properties", properties)
}
