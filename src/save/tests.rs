use super::*;
use crate::engine::Ruleset;
use crate::engine::samples::MODULES;

const CASE: &str = include_str!("../cases/bake_sale.json");

fn rules(year: u16) -> Result<Ruleset, String> {
    Ruleset::new(year, &MODULES, &[]).map_err(|problems| format!("{problems:?}"))
}

/// The example case, without the parts that only a case has.
fn saved() -> String {
    let Ok(Json::Table(mut table)) = Json::parse(CASE) else {
        panic!("the example isn't an object");
    };
    for name in ["id", "evidence", "source", "worked_by", "note", "expect"] {
        table.take(name).unwrap();
    }
    Json::Table(table).write()
}

/// What is wrong once one piece of text is replaced.
fn problems(old: &str, new: &str) -> Vec<String> {
    // On one line, so that tests don't depend on spacing.
    let text = saved().lines().map(str::trim).collect::<String>();
    assert_eq!(text.matches(old).count(), 1, "{old} in {text}");
    let error = read(&text.replace(old, new), rules).unwrap_err();
    error.iter().map(ToString::to_string).collect()
}

#[test]
fn reading_and_writing_agree() {
    let (saved, ruleset) = read(&saved(), rules).unwrap();
    assert_eq!(saved.year, 2025);
    let written = write(&saved.answers, &ruleset).write();
    let (again, _) = read(&written, rules).unwrap();
    assert!(saved.answers.facts().eq(again.answers.facts()));
    for fact in saved.answers.facts() {
        assert_eq!(saved.answers.get(fact), again.answers.get(fact), "{fact}");
    }
    assert_eq!(write(&again.answers, &ruleset).write(), written);

    // A blank box became zero or unchecked, a missing answer stayed missing, and the result
    // worked out elsewhere is still there.
    assert!(written.contains("\"given_away\": false"));
    assert!(!written.contains("wore_apron"));
    assert!(written.contains("\"of\": \"person/p2\""));
    // Nested rows stay with the item that holds them.
    let rows = <crate::engine::samples::sale::trays::Sales as crate::engine::ScopeName>::SCOPE;
    let rows = saved.answers.subjects(rows);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].to_string(), "trays.sales/t1/s1");
}

#[test]
fn a_mistake_says_where_it_is() {
    for (old, new, expected) in [
        (
            r#""takings": "300.00""#,
            r#""takngs": "300.00""#,
            "household.trays/t2.takngs: there is nothing with this name",
        ),
        (
            r#""takings": "300.00""#,
            r#""takings": 300"#,
            "household.trays/t2.takings: must be an amount in quotes, such as \"1234.50\"",
        ),
        (
            r#""takings": "300.00""#,
            r#""takings": "$300""#,
            "household.trays/t2.takings: `$300` is not a plain decimal number",
        ),
        (
            r#""takings": "300.00""#,
            r#""takings": "1.005""#,
            "household.trays/t2.takings: `1.005` is too many digits after the decimal point",
        ),
        (
            r#""joined": "2019-05-01""#,
            r#""joined": "2019-02-30""#,
            "household.people/p1.joined: `2019-02-30` is not a real date written like 1990-04-12",
        ),
        (
            r#""stayed_all_day": false"#,
            r#""stayed_all_day": "no""#,
            "household.dependents/d1.stayed_all_day: must be true or false",
        ),
        // Not a box on a piece of paper, so it can't be blank.
        (
            r#""stayed_all_day": false"#,
            r#""stayed_all_day": null"#,
            "household.dependents/d1.stayed_all_day: can't be blank. Leave it out if nobody has answered it",
        ),
        (
            r#""flavor": "lemon""#,
            r#""flavor": null"#,
            "household.trays/t1.flavor: can't be blank. Leave it out if nobody has answered it",
        ),
        (
            r#""double_width""#,
            r#""huge""#,
            "household.returns/r1.stall_size: `huge` isn't one of the choices",
        ),
        (
            r#""code": "N""#,
            r#""code": "EF""#,
            "household: sale.trays.extras.code of trays.extras/t1/e1 is `EF`, which isn't used this year",
        ),
        (
            r#""owner": "p2""#,
            r#""owner": "p3""#,
            "household: person/p3 isn't in the household",
        ),
        (
            r#""id": "t2""#,
            r#""id": "t1""#,
            "household: trays/t1 is listed twice",
        ),
        (
            r#"{"id": "p2"}"#,
            r#"{}"#,
            "household.people: every item needs an `id`: text with no spaces or slashes",
        ),
        (
            r#"{"id": "p2"}"#,
            r#"7"#,
            "household.people: every item must be an object",
        ),
        (
            r#""dependents": ["d1"],"#,
            "",
            "household.returns/r1.dependents: must be a list of ids, even if it is empty",
        ),
        (
            r#""people": ["p1","p2"]"#,
            r#""people": ["p1",2]"#,
            "household.returns/r1.people: every item must be an id",
        ),
        (
            r#""of": "person/p2""#,
            r#""of": "r1""#,
            "results[1]: needs an `of` that fits `town.person.most_on_one_flavor`, such as `person/p1`",
        ),
        (
            r#""fact": "town.person.most_on_one_flavor""#,
            r#""fact": "sale.person.joined""#,
            "results[1]: this is an answer, so it belongs in `household`",
        ),
        (
            r#""value": "150.00""#,
            r#""vlaue": "150.00""#,
            "results[1]: needs a `value`",
        ),
        (
            r#""format": 1"#,
            r#""format": 1,"extra": 2"#,
            "extra: there is nothing with this name",
        ),
    ] {
        let found = problems(old, new);
        assert!(
            found.contains(&expected.to_owned()),
            "{expected}: {found:?}"
        );
    }
    // A list that isn't there might have been forgotten.
    let found = problems(
        r#""other": {"items": []},"sales": {"items": []}"#,
        r#""other": {},"sales": []"#,
    );
    assert_eq!(
        found,
        [
            "household.trays/t2.other.items: must be a list, even if it is empty",
            "household.trays/t2.sales: must be an object with `complete` and `items`",
        ]
    );
    let twice = r#""of": "person/p2","value": "150.00"}"#;
    let again = format!(r#"{twice},{{"fact": "town.person.most_on_one_flavor",{twice}"#);
    assert_eq!(
        problems(twice, &again),
        ["results[2]: town.person.most_on_one_flavor of person/p2 is here twice"]
    );
}

#[test]
fn files_that_cannot_be_read_at_all() {
    for (text, expected) in [
        ("", "EOF"),
        ("[]", "must be an object"),
        ("{}", "format: must be 1"),
        (
            r#"{"format": 9, "year": 2025}"#,
            "format: this program can't read format 9",
        ),
        (r#"{"format": 1}"#, "year: must be a year, without quotes"),
        (r#"{"format": 1, "year": -1}"#, "year: isn't a year"),
        (
            r#"{"format": 1, "year": 2025}"#,
            "household: must be an object",
        ),
    ] {
        let problems = read(text, rules).unwrap_err();
        assert!(
            problems[0].to_string().contains(expected),
            "{text}: {problems:?}"
        );
    }
}

#[test]
fn the_schema_agrees_with_the_reader() {
    let schema = schema(&rules(2025).unwrap()).write();
    let schema = serde_json::from_str(&schema).unwrap();
    jsonschema::meta::validate(&schema).unwrap();
    let validator = jsonschema::draft202012::options()
        .should_validate_formats(true)
        .build(&schema)
        .unwrap();
    let valid = |text: &str| validator.is_valid(&serde_json::from_str(text).unwrap());

    let good = saved();
    let errors: Vec<_> = validator
        .iter_errors(&serde_json::from_str(&good).unwrap())
        .map(|error| error.to_string())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    let (read_back, ruleset) = read(&good, rules).unwrap();
    assert!(valid(&write(&read_back.answers, &ruleset).write()));

    for (old, new) in [
        (r#""takings": "300.00""#, r#""takngs": "300.00""#),
        (r#""takings": "300.00""#, r#""takings": 300"#),
        (r#""takings": "300.00""#, r#""takings": "1.005""#),
        (r#""joined": "2019-05-01""#, r#""joined": "2019-02-30""#),
        (r#""stayed_all_day": false"#, r#""stayed_all_day": null"#),
        (r#""flavor": "lemon""#, r#""flavor": null"#),
        (r#""double_width""#, r#""huge""#),
        // Not used until 2026.
        (r#""code": "N""#, r#""code": "EF""#),
        (r#""id": "p2""#, r#""id": "p/2""#),
        (r#""year": 2025"#, r#""year": 2024"#),
        (r#""sold_by_post""#, r#""town_share""#),
    ] {
        assert_eq!(good.matches(old).count(), 1, "{old}");
        let bad = good.replace(old, new);
        assert!(!valid(&bad), "the schema allows {new}");
        if !new.contains("2024") {
            assert!(read(&bad, rules).is_err(), "the reader allows {new}");
        }
    }
}
