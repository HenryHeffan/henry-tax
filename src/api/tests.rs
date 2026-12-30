use serde_json::Value;

use super::*;

fn parse(text: Result<String, String>) -> Value {
    serde_json::from_str(&text.unwrap()).unwrap()
}

const EMPTY: &str = r#"{"format": 1, "year": 2025, "household": {
    "returns": [{"id": "r1", "people": ["p1"], "dependents": [], "filing_status": "single"}],
    "people": [{"id": "p1"}]}}"#;

fn entry<'a>(list: &'a Value, fact: &str) -> &'a Value {
    let mut found = list.as_array().unwrap().iter();
    found.find(|entry| entry["fact"] == fact).unwrap()
}

#[test]
fn a_year_describes_itself() {
    assert_eq!(years(), [2023, 2024, 2025]);
    for year in years() {
        let year = parse(describe(year));
        let wages = entry(&year["facts"], "facts.w2s.states.wages");
        assert_eq!(wages["of"], "w2s.states");
        assert_eq!(wages["name"], "wages");
        assert_eq!(wages["paper"], "16");
        assert_eq!(wages["can_be_blank"], true);
        let status = entry(&year["facts"], "facts.filing_status");
        assert_eq!(status["choice"], true);
        assert!(
            status["codes"]
                .as_array()
                .unwrap()
                .contains(&"single".into())
        );
        let lists = year["lists"].as_array().unwrap();
        let coded = lists
            .iter()
            .find(|list| list["list"] == "w2s.coded")
            .unwrap();
        assert_eq!(
            (&coded["inside"], &coded["paper"]),
            (&"w2s".into(), &"12".into())
        );
        for result in year["returns"].as_array().unwrap() {
            entry(&year["results"], result["refund"].as_str().unwrap());
            entry(&year["results"], result["owed"].as_str().unwrap());
        }
    }
    assert!(describe(1999).is_err() && schema(1999).is_err());
    assert!(
        schema(2025)
            .unwrap()
            .contains("A henry-tax return for 2025")
    );
}

#[test]
fn an_unfinished_return_says_what_it_needs() {
    let reply = parse(evaluate(EMPTY));
    let refund = entry(&reply["results"], "us.refund");
    assert_eq!(
        (&refund["of"], &refund["value"]),
        (&"return/r1".into(), &Value::Null)
    );
    let missing = &refund["blocked"]["missing"];
    assert_eq!(entry(missing, "facts.person.birth_date")["of"], "person/p1");
    assert_eq!(
        entry(&reply["needed"], "facts.w2s.complete")["of"],
        "household"
    );
    assert_eq!(
        entry(&reply["results"], "us.found.other_status")["value"],
        false
    );
}

#[test]
fn a_limit_says_why() {
    let text = EMPTY.replace("single", "married_joint");
    let reply = parse(evaluate(&text));
    let refund = entry(&reply["results"], "us.refund");
    let gap = entry(
        &refund["blocked"]["unsupported"],
        "us.unhandled.other_status",
    );
    assert_eq!(gap["effect"], "unclear");
    assert_eq!(
        gap["reason"],
        "We only handle single filers and couples who file jointly so far."
    );
}

#[test]
fn problems_are_an_answer() {
    let reply = parse(evaluate("{"));
    assert_eq!(reply["problems"].as_array().unwrap().len(), 1);
    let text = EMPTY.replace(r#""id": "p1"}"#, r#""id": "p1", "blind": "yes"}"#);
    let reply = parse(evaluate(&text));
    assert!(
        reply["problems"][0]["at"]
            .as_str()
            .unwrap()
            .contains("blind"),
        "{reply}"
    );
    let reply = parse(explain("{", "us.agi", "return/r1"));
    assert_eq!(reply["problems"].as_array().unwrap().len(), 1);
}

#[test]
fn an_explanation_cites_its_source() {
    let reply = parse(explain(EMPTY, "us.found.other_status", "return/r1"));
    let steps = reply["steps"].as_array().unwrap();
    assert_eq!(steps[0]["outcome"]["fact"], "us.found.other_status");
    assert_eq!(steps[0]["source"]["from"], "rule");
    assert_eq!(
        steps[0]["source"]["cite"],
        "Instructions for Form 1040, Filing Status"
    );
    let sources: Vec<_> = steps
        .iter()
        .map(|step| step["source"]["from"].clone())
        .collect();
    assert!(sources.contains(&"answer".into()) && sources.contains(&"unanswered".into()));

    assert!(explain(EMPTY, "us.agi", "return/r2").is_err());
    assert!(explain(EMPTY, "us.agi", "person/p1").is_err());
    assert!(explain(EMPTY, "us.nothing", "return/r1").is_err());
}

#[cfg(feature = "types")]
#[test]
fn types_name_every_fact() {
    let types = typescript().unwrap();
    for part in [
        "| \"facts.w2s.wages\"",
        "| \"us.agi\"",
        "| \"w2s.coded\"",
        "\"II\"",
        "export type Outcome = {",
        "fact: AnswerFact",
    ] {
        assert!(types.contains(part), "{part}: {types}");
    }
}
