use serde_json::Value as Reply;

use super::*;
use crate::forms::{FormMap, Put, fields, title};
use crate::rulebook;

macro_rules! blanks {
    ($($path:literal)+) => {
        &[$(($path, include_bytes!(concat!("../../../forms-src/", $path, ".pdf")))),+]
    };
}

const BLANKS: &[(&str, &[u8])] = blanks! {
    "us/2023/f1040" "us/2024/f1040" "us/2025/f1040"
    "ny/2023/it201" "ny/2024/it201" "ny/2025/it201"
};

fn blank(path: &str) -> &'static [u8] {
    let found = BLANKS.iter().find(|(known, _)| *known == path);
    found.unwrap().1
}

/// A test case's return, without what makes it a test case.
fn saved(case: &str) -> String {
    let mut case: Reply = serde_json::from_str(case).unwrap();
    let case = case.as_object_mut().unwrap();
    case.retain(|key, _| ["format", "year", "household"].contains(&key.as_str()));
    serde_json::to_string(case).unwrap()
}

fn status(saved: &str, form: &str) -> Reply {
    let reply: Reply = serde_json::from_str(&forms(saved).unwrap()).unwrap();
    let mut forms = reply["forms"].as_array().unwrap().iter();
    forms.find(|status| status["form"] == form).unwrap().clone()
}

const TWO_JOBS_2025: &str = include_str!("../../../cases/us-ny-2025-city-two-jobs.json");

#[test]
fn every_map_fits_its_pdf_and_its_rules() {
    let mut checked = 0;
    for year in rulebook::YEARS {
        let ruleset = rulebook::for_year(year).unwrap();
        for form in forms::for_year(year).unwrap() {
            let blank = blank(form.path);
            assert_eq!(
                form.problems(blank, &ruleset),
                Vec::<String>::new(),
                "{}",
                form.path
            );
            // The right form for the right year, as the PDF itself says.
            let (named, _) = title(blank).unwrap();
            assert!(named.contains(form.title()), "{named}");
            assert!(named.contains(&year.to_string()), "{named}");
            checked += 1;
        }
    }
    assert_eq!(checked, BLANKS.len());
}

/// What a filled form shows. Each amount here is from the blind-worked case, beside the field that
/// was seen on that line when the page was drawn.
fn check(case: &str, path: &str, expected: &[(&str, &str)]) {
    let form = path.rsplit('/').next().unwrap();
    let saved = saved(case);
    let status = status(&saved, form);
    assert_eq!(status["ready"], true, "{status}");
    assert_eq!(status["pdf"], format!("{path}.pdf"));
    let pdf = pdf(&saved, form, "return/r1", false, blank(path)).unwrap();
    let filled: Vec<(String, String)> = (fields(&pdf).unwrap().into_iter())
        .filter_map(|(name, field)| {
            let value = match field.value? {
                Put::Text(text) => text,
                Put::Check(mark) => format!("X {mark}"),
            };
            let name = name
                .replace("topmostSubform[0].Page", "")
                .replace("[0]", "");
            Some((name, value))
        })
        .collect();
    let mut expected: Vec<(String, String)> = (expected.iter())
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    expected.sort();
    assert_eq!(filled, expected, "{path}");
}

#[test]
fn form_1040_for_2023() {
    let case = include_str!("../../../cases/us-ny-2023-city-two-jobs.json");
    let expected = [
        ("1.c1_3", "X 1"),
        ("1.f1_31", "60143"),                     // 1a
        ("1.f1_42", "303"),                       // 2b
        ("1.Line4a-11_ReadOrder.f1_53", "60446"), // 9
        ("1.Line4a-11_ReadOrder.f1_55", "60446"), // 11
        ("1.f1_56", "13850"),                     // 12
        ("1.f1_59", "46596"),                     // 15
        ("2.f2_02", "5554"),                      // 16
        ("2.f2_10", "5554"),                      // 24
        ("2.f2_11", "5564"),                      // 25a
        ("2.f2_22", "5564"),                      // 33
        ("2.f2_23", "10"),                        // 34
        ("2.f2_24", "10"),                        // 35a
    ];
    check(case, "us/2023/f1040", &expected);
}

#[test]
fn form_1040_for_2024() {
    let case = include_str!("../../../cases/us-ny-2024-city-two-jobs.json");
    let expected = [
        ("1.FilingStatus_ReadOrder.c1_3", "X 1"),
        ("1.f1_32", "58955"),                     // 1a
        ("1.f1_43", "395"),                       // 2b
        ("1.Line4a-11_ReadOrder.f1_54", "59350"), // 9
        ("1.Line4a-11_ReadOrder.f1_56", "59350"), // 11
        ("1.f1_57", "14600"),                     // 12
        ("1.f1_60", "44750"),                     // 15
        ("2.f2_02", "5141"),                      // 16
        ("2.f2_10", "5141"),                      // 24
        ("2.f2_11", "4819"),                      // 25a
        ("2.f2_22", "4819"),                      // 33
        ("2.f2_28", "322"),                       // 37
    ];
    check(case, "us/2024/f1040", &expected);
}

#[test]
fn form_1040_for_2025() {
    let expected = [
        ("1.Checkbox_ReadOrder.c1_8", "X 1"),
        ("1.f1_47", "67125"), // 1a
        ("1.f1_59", "612"),   // 2b
        ("1.f1_73", "67737"), // 9
        ("1.f1_75", "67737"), // 11a
        ("2.f2_01", "67737"), // 11b
        ("2.f2_02", "15750"), // 12e
        ("2.f2_06", "51987"), // 15
        ("2.f2_08", "6349"),  // 16
        ("2.f2_16", "6349"),  // 24
        ("2.f2_17", "6101"),  // 25a
        ("2.f2_29", "6101"),  // 33
        ("2.f2_35", "248"),   // 37
    ];
    check(TWO_JOBS_2025, "us/2025/f1040", &expected);
}

/// New York's fields are named after their lines, and are the same in every year.
fn it_201(
    birth_date: &'static str,
    amounts: [&'static str; 16],
) -> Vec<(&'static str, &'static str)> {
    let lines = [
        "Line1", "Line2", "Line19", "Line33", "Line37", "Line39", "Line47a", "Line61", "Line69",
        "Line69a", "Line72", "Line73", "Line76", "Line80", "Line34", "Line59",
    ];
    let mut expected: Vec<_> = lines.into_iter().zip(amounts).collect();
    let same = [
        ("Line17", "Line19"),
        ("Line38", "Line37"),
        ("Line44", "Line39"),
        ("Line54", "Line47a"),
        ("Line62", "Line61"),
    ];
    for (line, as_on) in same {
        let (_, amount) = expected.iter().find(|(line, _)| *line == as_on).unwrap();
        expected.push((line, amount));
    }
    expected.extend([
        ("TP_DOB", birth_date),
        ("Filing_status", "X 1 Single"),
        ("Itemized", "X no"),
        ("Dependent", "X no"),
        ("Foreign_account", "X no"),
    ]);
    expected
}

#[test]
fn form_it_201_for_2023() {
    let case = include_str!("../../../cases/us-ny-2023-city-two-jobs.json");
    let expected = it_201(
        "06141988",
        [
            "60143", "303", "60446", "60446", "52446", "2719", "1907", "4626", "63", "113", "2514",
            "1698", "4388", "238", "8000", "0",
        ],
    );
    check(case, "ny/2023/it201", &expected);
}

#[test]
fn form_it_201_for_2024() {
    let case = include_str!("../../../cases/us-ny-2024-city-two-jobs.json");
    let expected = it_201(
        "03301991",
        [
            "58955", "395", "59350", "59350", "51350", "2661", "1866", "4527", "63", "111", "2395",
            "1638", "4207", "320", "8000", "0",
        ],
    );
    check(case, "ny/2024/it201", &expected);
}

#[test]
fn form_it_201_for_2025() {
    let expected = it_201(
        "07211985",
        [
            "67125", "612", "67737", "67737", "59737", "3120", "2190", "5310", "63", "130", "2753",
            "1624", "4570", "740", "8000", "0",
        ],
    );
    check(TWO_JOBS_2025, "ny/2025/it201", &expected);
}

#[test]
fn a_final_form_is_refused_while_something_is_missing_or_unsupported() {
    let path = "us/2025/f1040";
    let make = |saved: &str, draft| pdf(saved, "f1040", "return/r1", draft, blank(path));
    let ready = saved(TWO_JOBS_2025);
    let missing = ready.replace(r#""blind":false,"#, "");
    let unsupported = ready.replace(r#""someone_died":false"#, r#""someone_died":true"#);
    // Nothing on a form shows this answer, but the result still depends on it.
    let hidden = ready.replace(r#""had_marketplace_insurance":false,"#, "");
    for (changed, list, fact) in [
        (&missing, "missing", "facts.person.blind"),
        (&unsupported, "unsupported", "us.unhandled.someone_died"),
        (&hidden, "missing", "facts.had_marketplace_insurance"),
    ] {
        assert_ne!(*changed, ready);
        let status = status(changed, "f1040");
        assert_eq!(status["ready"], false);
        let mut facts = status["blocked"][list].as_array().unwrap().iter();
        assert!(facts.any(|entry| entry["fact"] == fact), "{status}");
        assert!(
            make(changed, false)
                .unwrap_err()
                .contains("only be a draft")
        );

        // The draft still has what is known, and not what isn't.
        let draft = fields(&make(changed, true).unwrap()).unwrap();
        let shows = |name: &str| draft[&format!("topmostSubform[0].{name}")].value.clone();
        assert_eq!(shows("Page1[0].f1_47[0]"), Some(Put::Text("67125".into())));
        assert_eq!(shows("Page2[0].f2_35[0]"), None);
    }
}

#[test]
fn only_the_right_pdf_and_names_work() {
    let saved = saved(TWO_JOBS_2025);
    let right = blank("us/2025/f1040");
    let try_with = |form, of, blank| pdf(&saved, form, of, true, blank).unwrap_err();
    let error = try_with("f1040", "return/r1", blank("us/2024/f1040"));
    assert!(error.contains("isn't the official Form 1040"), "{error}");
    let error = try_with("f9999", "return/r1", right);
    assert_eq!(error, "there is no form `f9999` for 2025");
    assert!(try_with("f1040", "return/r2", right).contains("there is no `return/r2`"));
    assert!(try_with("f1040", "person/p1", right).contains("there is no `person/p1`"));
    assert!(pdf("{", "f1040", "return/r1", true, right).is_err());
    let reply: Reply = serde_json::from_str(&forms("{").unwrap()).unwrap();
    assert_eq!(reply["problems"].as_array().unwrap().len(), 1);
}

/// Places a small map on a return with one person and one 1099-INT.
fn place(lines: &str, more: &str) -> Placed {
    let map = format!(r#"{{"title": "Test", "lines": [{lines}] {more}}}"#);
    let map = FormMap::read(&map).unwrap();
    let (saved, ruleset) = read(&saved(TWO_JOBS_2025)).ok().unwrap();
    let evaluation = evaluation(&ruleset, &saved).ok().unwrap();
    map.place(&Filer {
        ruleset: &ruleset,
        evaluation: &evaluation,
        tax_return: &saved.answers.returns()[0],
    })
}

#[test]
fn a_list_fills_one_row_for_each_item() {
    let line = |fields: &str| {
        format!(
            r#"{{"label": "1", "fact": "facts.w2s.employer_ein", "field": [{fields}], "format": "text"}}"#
        )
    };
    let placed = place(&line(r#""a", "b", "c""#), "");
    let ein = |field: &str, ein: &str| (field.to_owned(), Put::Text(ein.into()));
    assert_eq!(
        placed.values,
        [ein("a", "00-0000001"), ein("b", "00-0000002")]
    );
    assert!(placed.is_ready());
    let placed = place(&line(r#""a""#), "");
    assert!(!placed.is_ready() && placed.problems[0].contains("more of these than"));
}

#[test]
fn what_a_form_cannot_show_stops_it() {
    // Copied from a W-2, so it has cents.
    let cents =
        r#"{"label": "1", "fact": "facts.w2s.wages", "field": ["a", "b"], "format": "dollars"}"#;
    let placed = place(cents, "");
    assert_eq!(placed.values, []);
    assert_eq!(
        placed.problems[0],
        "1: 52316.45 has cents, and the form takes whole dollars"
    );
    let unplaced = r#", "unplaced": [{"fact": "us.agi", "why": "a test", "must_be_zero": true}]"#;
    assert!(place("", unplaced).problems[0].contains("isn't zero"));
    assert!(place("", &unplaced.replace("us.agi", "us.refund")).is_ready());
}

#[test]
fn a_spouse_and_a_whole_form_can_be_left_out() {
    let person = |number: u8| {
        format!(
            r#"{{"label": "1", "fact": "facts.person.birth_date", "person": {number}, "field": "a", "format": "date"}}"#
        )
    };
    assert_eq!(place(&person(1), "").values.len(), 1);
    let nobody = place(&person(2), "");
    assert!(nobody.values.is_empty() && nobody.is_ready());

    let needed = |fact: &str| place(&person(1), &format!(r#", "needed_if": "{fact}""#));
    let left_out = needed("facts.has_foreign_accounts");
    assert_eq!((left_out.needed, left_out.values.len()), (Some(false), 0));
    let filed = needed("ny.city.resident");
    assert_eq!((filed.needed, filed.values.len()), (Some(true), 1));
    assert_eq!(needed("us.agi").needed, None);
}

/// Every amount that a blind-worked case expects is on each line that the map has for it.
fn check_couple(case: &str, path: &str, map: &str) {
    let form = path.rsplit('/').next().unwrap();
    let pdf = pdf(&saved(case), form, "return/r1", false, blank(path)).unwrap();
    let filled = fields(&pdf).unwrap();
    let map: Reply = serde_json::from_str(map).unwrap();
    let case: Reply = serde_json::from_str(case).unwrap();
    let expected = case["expect"].as_array().unwrap();
    let mut checked = 0;
    for line in map["lines"].as_array().unwrap() {
        let mut same = expected.iter().filter(|e| e["fact"] == line["fact"]);
        let Some(expected) = same.next().filter(|_| line["format"] == "dollars") else {
            continue;
        };
        let amount = expected["value"].as_str().unwrap();
        let blank = amount == "0" && line["blank_if_zero"] == true;
        let expected = (!blank).then(|| Put::Text(amount.into()));
        let field = line["field"].as_str().unwrap();
        assert_eq!(filled[field].value, expected, "{path} {}", line["label"]);
        checked += 1;
    }
    assert!(checked > 15, "{path} only had {checked}");
}

macro_rules! check_couples {
    ($($case:literal $year:literal)+) => {$(
        let case = include_str!(concat!("../../../cases/us-ny-", $case, ".json"));
        check_couple(
            case,
            concat!("us/", $year, "/f1040"),
            include_str!(concat!("../../../forms-src/us/", $year, "/f1040.map.json")),
        );
        check_couple(
            case,
            concat!("ny/", $year, "/it201"),
            include_str!(concat!("../../../forms-src/ny/", $year, "/it201.map.json")),
        );
    )+};
}

#[test]
fn couples_with_dividends_and_retirement_income() {
    check_couples! {
        "2023-retired-couple-iras-and-pensions" "2023"
        "2024-couple-index-funds" "2024"
        "2025-retired-couple-dividends" "2025"
    }
}
