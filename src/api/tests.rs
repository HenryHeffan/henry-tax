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
    let reason = gap["reason"].as_str().unwrap();
    assert!(
        reason.starts_with(
            "So far we handle single filers, couples who file jointly, and heads of household who were unmarried, list a child or relative who lived with them and paid more than half the cost of their home, or did that for a parent who lived somewhere else."
        ),
        "{reason}"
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
        "Instructions for Form 1040, Filing Status, and Head of Household, Tests 1 and 2"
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

/// The household of a case, as a saved return.
fn household(case: &str) -> Value {
    let case: Value = serde_json::from_str(case).unwrap();
    serde_json::json!({"format": 1, "year": case["year"], "household": case["household"]})
}

// The totals are from the notes of these cases, which were worked out by hand.
#[test]
fn choices_are_compared_over_every_return() {
    let names = ["Federal".to_owned(), "Massachusetts".to_owned()];
    for (case, standard, itemized, saves) in [
        (
            include_str!("../../cases/us-ma-2023-chooses-to-itemize-for-medical-costs.json"),
            "-304",
            "-702",
            "398",
        ),
        (
            include_str!("../../cases/us-ma-2024-chooses-to-itemize-for-medical-costs.json"),
            "-201",
            "-728",
            "527",
        ),
        (
            include_str!(
                "../../cases/us-ma-2025-keeps-the-standard-deduction-with-medical-costs.json"
            ),
            "-253",
            "-629",
            "376",
        ),
    ] {
        let mut saved = household(case);
        // It doesn't matter what is chosen now, or whether anything is.
        for chosen in [Some("standard"), Some("itemized"), None] {
            let answers = saved["household"]["returns"][0].as_object_mut().unwrap();
            answers.remove("federal_deduction");
            if let Some(chosen) = chosen {
                answers.insert("federal_deduction".into(), chosen.into());
            }
            let reply = parse(compare(&saved.to_string(), &names));
            let choice = &reply["choices"][0];
            assert_eq!(choice["fact"], "facts.federal_deduction");
            assert_eq!(choice["best"], "itemized");
            let dollars = |amount: &Value| amount.as_str().unwrap().replace(".00", "");
            assert_eq!(dollars(&choice["saves"]), saves);
            assert_eq!(dollars(&choice["options"][0]["total"]), standard);
            assert_eq!(dollars(&choice["options"][1]["total"]), itemized);
        }

        // Nothing is best while a return can't be finished.
        saved["household"]["w2s"]["items"][0]["federal_withheld"] = Value::Null;
        let person = saved["household"]["people"][0].as_object_mut().unwrap();
        person.remove("massachusetts_person.health_insurance");
        let reply = parse(compare(&saved.to_string(), &names));
        let choice = &reply["choices"][0];
        assert!(choice["best"].is_null() && choice["saves"].is_null());
        assert!(choice["options"][0]["total"].is_null());

        // Without the medical costs there is nothing to choose.
        saved["household"]["deductions"]["items"] = serde_json::json!([]);
        let reply = parse(compare(&saved.to_string(), &names));
        assert_eq!(reply["choices"], serde_json::json!([]));
    }
    assert!(compare(EMPTY, &["Texas".into()]).is_err());
}
