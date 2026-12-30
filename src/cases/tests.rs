use super::*;
use crate::engine::samples::MODULES;

const CASE: &str = include_str!("bake_sale.json");

fn rules(year: u16) -> Result<Ruleset, String> {
    if year > 2025 {
        return Err("too late".into());
    }
    Ruleset::new(year, &MODULES, &[]).map_err(|problems| format!("{problems:?}"))
}

/// The case with one piece of text replaced.
fn with(old: &str, new: &str) -> Report {
    assert_eq!(CASE.matches(old).count(), 1, "{old}");
    run_with(&CASE.replace(old, new), rules)
}

#[test]
fn a_case_runs_from_file_to_result() {
    let report = run_with(CASE, rules);
    assert_eq!(report.broken, [""; 0]);
    assert_eq!(report.failures, [""; 0]);
    assert_eq!((report.id.as_str(), report.pending), ("bake-sale", false));
    assert!(!report.blocks());
}

#[test]
fn a_wrong_answer_fails() {
    let report = with(r#""value": "551""#, r#""value": "550""#);
    assert_eq!(
        report.failures,
        ["town.profit of return/r1: expected 550.00, got 551.00"]
    );
    assert!(report.blocks());

    let report = with(r#""value": 0"#, r#""value": 1"#);
    assert_eq!(
        report.failures,
        ["town.full_helpers of return/r1: expected 1, got 0"]
    );

    let report = with(r#""joined": "2019-05-01" }"#, r#""joined": "2019-05-01" }"#);
    assert!(report.failures.is_empty());

    // What blocks a result is part of the answer.
    let report = with(
        r#""missing": [{ "fact": "sale.trays.extras.complete", "of": "trays/t2" }]"#,
        r#""value": "0""#,
    );
    assert_eq!(
        report.failures,
        ["town.person.nut_charges of person/p2: expected 0.00, \
          got missing sale.trays.extras.complete of trays/t2"]
    );
    let report = with(
        r#""unsupported": [{ "fact": "town.postage_refund" }]"#,
        r#""missing": [{ "fact": "sale.sold_by_post" }], "unsupported": []"#,
    );
    assert_eq!(
        report.failures,
        [
            "town.postage_refund of return/r1: expected missing sale.sold_by_post of return/r1, \
          got unsupported town.postage_refund of return/r1"
        ]
    );
}

#[test]
fn a_pending_case_may_fail_but_not_be_broken() {
    let pending = |old: &str, new: &str| {
        let case = CASE.replacen("\"year\"", "\"pending\": true, \"year\"", 1);
        assert_eq!(case.matches(old).count(), 1, "{old}");
        run_with(&case.replace(old, new), rules)
    };
    // Waiting for a rule, a fact that isn't declared yet, or a year.
    for (old, new) in [
        (r#""value": "551""#, r#""value": "550""#),
        ("town.town_share", "town.not_yet"),
        ("\"year\": 2025", "\"year\": 2026"),
    ] {
        let report = pending(old, new);
        assert_eq!(report.failures.len(), 1, "{report:?}");
        assert!(report.pending && !report.blocks());
    }
    let report = pending("\"id\": \"bake-sale\"", "\"id\": \"\"");
    assert!(report.pending && report.blocks());
}

#[test]
fn a_case_must_say_where_it_came_from() {
    for (old, new, expected) in [
        ("\"id\": \"bake-sale\"", "\"id\": 1", "`id` must be text"),
        ("\"id\": \"bake-sale\",", "", "needs an `id`"),
        ("blind-worked", "our-engine", "`evidence` must be official"),
        ("\"source\": ", "\"note2\": ", "needs a `source`"),
        (
            "\"worked_by\": \"the test author\",",
            "",
            "needs `worked_by`",
        ),
        (
            "\"note\": \"Shows every part of the format.\"",
            "\"note\": 3",
            "`note` must be text",
        ),
        (
            "\"year\"",
            "\"pending\": 1, \"year\"",
            "`pending` must be true or false",
        ),
        (
            "\"expect\": [",
            "\"expect\": [], \"x\": [",
            "needs `expect`",
        ),
        (
            "\"format\": 1",
            "\"format\": 2",
            "format: this program can't read format 2",
        ),
        ("\"year\": 2025,", "", "year: must be a year"),
        ("{\n  \"format\"", "[{\n  \"format\"", "line"),
    ] {
        let report = with(old, new);
        let found = report.broken.iter().any(|line| line.contains(expected));
        assert!(found && report.blocks(), "{expected}: {report:?}");
    }
    assert_eq!(run_with("[]", rules).broken, ["must be an object"]);

    let working = ", \"working\": \"One sticker\"";
    let report = with(working, "");
    assert_eq!(
        report.failures,
        ["expect[11]: needs `working`, which shows how it was worked out"]
    );
    let official = CASE
        .replace("blind-worked", "official")
        .replace(working, "");
    assert!(run_with(&official, rules).failures.is_empty());
}

#[test]
fn mistakes_in_what_is_expected() {
    for (old, new, expected) in [
        (
            "\"town.profit\"",
            "\"town.profits\"",
            "expect[6]: there is no fact `town.profits`",
        ),
        (
            "\"value\": \"551\", ",
            "",
            "expect[6]: needs `value`, `missing` or `unsupported`",
        ),
        (
            "\"value\": \"551\"",
            "\"value\": 551",
            "expect[6]: must be an amount in quotes",
        ),
        (
            "\"value\": \"551\"",
            "\"value\": \"551\", \"vlaue\": 1",
            "expect[6].vlaue: there is nothing",
        ),
        (
            "\"value\": \"551\"",
            "\"value\": \"551\", \"missing\": []",
            "expect[6].value: there is nothing",
        ),
        (
            "\"of\": \"trays/t2\"",
            "\"of\": \"tray/t2\"",
            "expect[12].missing[1]: needs an `of`",
        ),
        ("\"of\": \"dependent/d1\", ", "", "such as `dependent/d1`"),
    ] {
        let report = with(old, new);
        let found = report.failures.iter().any(|line| line.contains(expected));
        assert!(found && report.blocks(), "{expected}: {report:?}");
    }
}

#[test]
fn a_year_comparison_lists_only_what_differs() {
    // 2024: double width is 1100, with no power fee. 10% of 500, and 20% of 201.
    assert_eq!(
        compare_with(CASE, 2024, rules).unwrap(),
        [
            "town.costs of return/r1: 1250.00 in 2025, 1100.00 in 2024",
            "town.profit of return/r1: 551.00 in 2025, 701.00 in 2024",
            "town.town_share of return/r1: 60.00 in 2025, 90.00 in 2024",
        ]
    );
    assert!(compare_with(CASE, 2025, rules).unwrap().is_empty());
    assert_eq!(
        compare_with(CASE, 2026, rules),
        Err(vec!["too late".into()])
    );
    // A sticker that started in 2024.
    let newer = CASE.replace("\"N\"", "\"GF\"");
    let error = compare_with(&newer, 2023, rules).unwrap_err();
    assert!(error[0].starts_with("in 2023, household: "), "{error:?}");
    assert!(
        error[0].contains("`GF`, which isn't used this year"),
        "{error:?}"
    );
}

#[test]
fn the_real_rules_are_used() {
    // They have no facts yet, so the bake sale means nothing to them.
    let report = run(CASE);
    assert_eq!(report.id, "bake-sale");
    assert!(
        report
            .failures
            .iter()
            .any(|line| line.contains("there is no fact `town.costs`"))
    );
    let problems = compare(CASE, 2024).unwrap_err();
    assert!(
        problems[0].starts_with("in 2025, household"),
        "{problems:?}"
    );
    assert!(
        schema(2025)
            .unwrap()
            .contains("A henry-tax return for 2025")
    );
    assert!(schema(1999).is_err());
}

#[test]
fn every_kind_of_evidence_needs_a_source() {
    let source = "\"source\": \"Invented rules for a bake sale, not tax law\",";
    for evidence in ["official", "blind-worked", "other-engine"] {
        let case = CASE.replace("blind-worked", evidence);
        assert!(run_with(&case, rules).broken.is_empty(), "{evidence}");
        let report = run_with(&case.replace(source, ""), rules);
        assert_eq!(report.broken.len(), 1, "{evidence}: {report:?}");
        assert!(report.broken[0].starts_with("needs a `source`"));
    }
    // Spaces don't count as an answer.
    let report = with("\"the test author\"", "\"  \"");
    assert!(
        report
            .broken
            .contains(&"`worked_by` must be text".to_owned()),
        "{report:?}"
    );
}

#[test]
fn a_blocked_result_is_not_a_test_of_the_rule() {
    let expected: Vec<_> = expects(CASE).into_iter().map(|(_, fact)| fact).collect();
    assert!(expected.contains(&"town.costs".to_owned()));
    // The case only expects this to be unsupported.
    assert!(!expected.contains(&"town.postage_refund".to_owned()));
}
