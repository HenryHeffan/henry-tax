use serde_json::Value as Reply;

use super::*;
use crate::forms::{FormMap, Put, fields, title, unshown};
use crate::rulebook;

macro_rules! blanks {
    ($($path:literal)+) => {
        &[$((
            $path,
            include_bytes!(concat!("../../../forms-src/", $path, ".pdf")),
            include_str!(concat!("../../../forms-src/", $path, ".map.json")),
        )),+]
    };
}

/// Every form that we can fill in, with its PDF and its map.
const BLANKS: &[(&str, &[u8], &str)] = blanks! {
    "us/2023/f1040" "us/2023/f1040s1" "us/2023/f1040s2" "us/2023/f1040s3" "us/2023/f1040sa"
    "us/2023/f1040sb" "us/2023/f1040sc" "us/2023/f1040sse" "us/2023/f1040sd" "us/2023/f8995" "us/2023/f8995a" "us/2023/f1040sei" "us/2023/f1040s8" "us/2023/f8959"
    "us/2023/f8960" "us/2023/f8889" "us/2023/f2441" "us/2023/f8863" "us/2023/f8880" "us/2024/f1040" "us/2024/f1040s1" "us/2024/f1040s2" "us/2024/f1040s3"
    "us/2024/f1040sa" "us/2024/f1040sb" "us/2024/f1040sc" "us/2024/f1040sse" "us/2024/f1040sd" "us/2024/f8995" "us/2024/f8995a"
    "us/2024/f1040sei" "us/2024/f1040s8" "us/2024/f8959" "us/2024/f8960" "us/2024/f8889" "us/2024/f2441" "us/2024/f8863" "us/2024/f8880" "us/2025/f1040" "us/2025/f1040s1" "us/2025/f1040s1a"
    "us/2025/f1040s2" "us/2025/f1040s3" "us/2025/f1040sa" "us/2025/f1040sb" "us/2025/f1040sc" "us/2025/f1040sse" "us/2025/f1040sd"
    "us/2025/f8995" "us/2025/f8995a" "us/2025/f1040sei" "us/2025/f1040s8" "us/2025/f8959" "us/2025/f8960" "us/2025/f8889" "us/2025/f2441" "us/2025/f8863" "us/2025/f8880"
    "ma/2023/form1" "ma/2023/schhc" "ma/2023/schdi" "ma/2023/schb" "ma/2023/schc" "ma/2023/schd" "ma/2023/schx" "ma/2023/schy" "ma/2023/schojc" "ma/2024/form1" "ma/2024/schhc" "ma/2024/schdi" "ma/2024/schb" "ma/2024/schc" "ma/2024/schd" "ma/2024/schx" "ma/2024/schy" "ma/2024/schojc" "ma/2025/form1" "ma/2025/schhc" "ma/2025/schdi" "ma/2025/schb" "ma/2025/schc" "ma/2025/schd" "ma/2025/schx" "ma/2025/schy" "ma/2025/schojc" "ma/2025/sch62wh"
    "ny/2023/it201" "ny/2023/it112r" "ny/2023/it196" "ny/2023/it213" "ny/2023/it215" "ny/2023/it216" "ny/2023/it2" "ny/2023/it1099r" "ny/2024/it201" "ny/2024/it112r" "ny/2024/it196" "ny/2024/it213" "ny/2024/it215" "ny/2024/it216" "ny/2024/it2" "ny/2024/it1099r"
    "ny/2025/it201" "ny/2025/it112r" "ny/2025/it196" "ny/2025/it213" "ny/2025/it215" "ny/2025/it216" "ny/2025/it270" "ny/2025/it2" "ny/2025/it1099r"
};

/// Forms that we can only name, for each year.
const NAMED_ONLY: [&str; 2] = ["f6251", "f8606"];

fn blank(path: &str) -> &'static [u8] {
    let found = BLANKS.iter().find(|(known, ..)| *known == path);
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

/// One test for each year, so that they can run at the same time.
macro_rules! every_year {
    ($check:ident: $($name:ident = $year:literal)+) => {
        $(
            #[test]
            fn $name() {
                $check($year);
            }
        )+

        #[test]
        fn no_year_is_left_out() {
            assert!(rulebook::YEARS.eq([$($year),+]));
        }
    };
}

every_year! {
    every_map_fits_its_pdf_and_its_rules:
    maps_for_2023 = 2023
    maps_for_2024 = 2024
    maps_for_2025 = 2025
}

fn every_map_fits_its_pdf_and_its_rules(year: u16) {
    let mut checked = 0;
    let ruleset = rulebook::for_year(year).unwrap();
    let forms = forms::for_year(year).unwrap();
    for form in &forms {
        let blank = (!NAMED_ONLY.contains(&form.name())).then(|| blank(form.path));
        let problems = form.problems(blank, &ruleset);
        assert_eq!(problems, Vec::<String>::new(), "{}", form.path);
        let Some(blank) = blank else {
            continue;
        };
        // The right form for the right year, as the PDF itself says.
        // These don't have a title that says so. Someone read the form's name and year on the page itself.
        if [
            "ma/2023/schb",
            "ma/2023/schdi",
            "ma/2023/schojc",
            "ny/2025/it213",
        ]
        .contains(&form.path)
        {
            checked += 1;
            continue;
        }
        let (named, _) = title(blank).unwrap();
        assert!(named.contains(form.title()), "{named}");
        assert!(named.contains(&year.to_string()), "{named}");
        checked += 1;
    }
    assert_eq!(unshown(&forms, &ruleset), Vec::<String>::new(), "{year}");
    let this_year = format!("/{year}/");
    let blanks = BLANKS.iter().filter(|(path, ..)| path.contains(&this_year));
    assert_eq!(checked, blanks.count());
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
                Put::Text(text) | Put::Spaced { text, .. } => text,
                Put::Check(mark) => format!("X {mark}"),
                Put::Drawn { .. } => return None,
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
        ("1.c1_4[1]", "X 2"),                     // No digital assets
        ("1.f1_31", "60143"),                     // 1a
        ("1.f1_40", "60143"),                     // 1z
        ("1.f1_42", "303"),                       // 2b
        ("1.Line4a-11_ReadOrder.f1_53", "60446"), // 9
        ("1.Line4a-11_ReadOrder.f1_55", "60446"), // 11
        ("1.f1_56", "13850"),                     // 12
        ("1.f1_58", "13850"),                     // 14
        ("1.f1_59", "46596"),                     // 15
        ("2.f2_02", "5554"),                      // 16
        ("2.f2_04", "5554"),                      // 18
        ("2.f2_08", "5554"),                      // 22
        ("2.f2_10", "5554"),                      // 24
        ("2.f2_11", "5564"),                      // 25a
        ("2.f2_14", "5564"),                      // 25d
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
        ("1.c1_5[1]", "X 2"),                     // No digital assets
        ("1.f1_32", "58955"),                     // 1a
        ("1.f1_41", "58955"),                     // 1z
        ("1.f1_43", "395"),                       // 2b
        ("1.Line4a-11_ReadOrder.f1_54", "59350"), // 9
        ("1.Line4a-11_ReadOrder.f1_56", "59350"), // 11
        ("1.f1_57", "14600"),                     // 12
        ("1.f1_59", "14600"),                     // 14
        ("1.f1_60", "44750"),                     // 15
        ("2.f2_02", "5141"),                      // 16
        ("2.f2_04", "5141"),                      // 18
        ("2.f2_08", "5141"),                      // 22
        ("2.f2_10", "5141"),                      // 24
        ("2.f2_11", "4819"),                      // 25a
        ("2.f2_14", "4819"),                      // 25d
        ("2.f2_22", "4819"),                      // 33
        ("2.f2_28", "322"),                       // 37
    ];
    check(case, "us/2024/f1040", &expected);
}

#[test]
fn form_1040_for_2025() {
    let expected = [
        ("1.Checkbox_ReadOrder.c1_8", "X 1"),
        ("1.c1_10[1]", "X 2"), // No digital assets
        ("1.f1_47", "67125"),  // 1a
        ("1.f1_57", "67125"),  // 1z
        ("1.f1_59", "612"),    // 2b
        ("1.f1_73", "67737"),  // 9
        ("1.f1_75", "67737"),  // 11a
        ("2.f2_01", "67737"),  // 11b
        ("2.f2_02", "15750"),  // 12e
        ("2.f2_05", "15750"),  // 14
        ("2.f2_06", "51987"),  // 15
        ("2.f2_08", "6349"),   // 16
        ("2.f2_10", "6349"),   // 18
        ("2.f2_14", "6349"),   // 22
        ("2.f2_16", "6349"),   // 24
        ("2.f2_17", "6101"),   // 25a
        ("2.f2_20", "6101"),   // 25d
        ("2.f2_29", "6101"),   // 33
        ("2.f2_35", "248"),    // 37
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
        ("Line24", "Line19"),
        ("Line35", "Line37"),
        ("Line38", "Line37"),
        ("Line44", "Line39"),
        ("Line46", "Line39"),
        ("Line47", "Line37"),
        ("Line49", "Line47a"),
        ("Line52", "Line47a"),
        ("Line54", "Line47a"),
        ("Line58", "Line47a"),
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
        ("34Deduction", "X Standard"),
        ("Dependent", "X no"),
        ("Foreign_account", "X no"),
        // The questions about Yonkers, and 12 months in New York City.
        ("yonkers_freeze_credit", "X no"),
        ("D4", "X no"),
        ("F1_NYC", "12"),
    ]);
    expected
}

#[test]
fn form_it_201_for_2023() {
    let case = include_str!("../../../cases/us-ny-2023-city-two-jobs.json");
    let expected = it_201(
        "06141988",
        [
            "60143", "303", "60446", "60446", "52446", "2719", "1907", "4626", "63", "113", "2513",
            "1697", "4386", "240", "8000", "0",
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
        placed.copies[0],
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
    assert_eq!(placed.copies[0], []);
    assert_eq!(
        placed.problems[0],
        "1: 52316.45 has cents, and the form takes whole dollars"
    );
    let unplaced = r#", "unplaced": [{"fact": "us.agi", "why": "a test", "must_be_zero": true}]"#;
    assert!(place("", unplaced).problems[0].contains("isn't zero"));
    assert!(place("", &unplaced.replace("us.agi", "us.refund")).is_ready());
}

#[test]
fn a_line_can_be_blank_without_another_fact() {
    let line = |other: &str| {
        let line = r#"{"label": "1", "fact": "us.refund", "field": "a", "format": "dollars""#;
        place(&format!(r#"{line}, "blank_unless": "{other}"}}"#), "")
    };
    // Nothing is refunded on this return.
    let zero = ("a".to_owned(), Put::Text("0".into()));
    assert_eq!(line("us.agi").copies[0], [zero]);
    let without = line("us.refund");
    assert!(without.copies[0].is_empty() && without.is_ready());
    assert!(!line("us.nothing").is_ready());
}

/// The answers are invented. 85% of the benefits is the most that can be taxed, and with this much
/// other income it is.
#[test]
fn social_security_is_on_both_returns() {
    let mut with: Reply = serde_json::from_str(&saved(TWO_JOBS_2025)).unwrap();
    with["household"]["returns"][0]["has_unusual_benefits"] = false.into();
    with["household"]["benefit_forms"]["items"] = serde_json::json!([
        { "id": "s1", "owner": "p1", "benefits": "1000.00", "federal_withheld": null }
    ]);
    let with = with.to_string();
    let shows = |saved: &str, form: &str, path: &str, names: [&str; 2]| {
        let pdf = pdf(saved, form, "return/r1", false, blank(path)).unwrap();
        let filled = fields(&pdf).unwrap();
        names.map(|name| match &filled[name].value {
            Some(Put::Text(text)) => text.clone(),
            _ => String::new(),
        })
    };
    let federal = [
        "topmostSubform[0].Page1[0].f1_68[0]", // 6a
        "topmostSubform[0].Page1[0].f1_69[0]", // 6b
    ];
    let state = ["Line15", "Line27"];
    let without = saved(TWO_JOBS_2025);
    let federal = |saved: &str| shows(saved, "f1040", "us/2025/f1040", federal);
    let state = |saved: &str| shows(saved, "it201", "ny/2025/it201", state);
    assert_eq!(federal(&with), ["1000", "850"]);
    assert_eq!(state(&with), ["850", "850"]);
    assert_eq!(federal(&without), ["", ""]);
    assert_eq!(state(&without), ["", ""]);
}

/// Everything on the form that starts with `prefix`, without it.
fn shown(pdf: &[u8], prefix: &str) -> Vec<(String, String)> {
    let filled = fields(pdf).unwrap().into_iter();
    filled
        .filter_map(|(name, field)| {
            let name = name.strip_prefix(prefix)?.to_owned();
            match field.value? {
                Put::Text(text) | Put::Spaced { text, .. } => Some((name, text)),
                Put::Check(mark) => Some((name, format!("X {mark}"))),
                Put::Drawn { .. } => None,
            }
        })
        .collect()
}

/// The answers are invented. The form says that a W-2 with more than four items in box 12 goes on in
/// another record, with the same boxes a to c, and that 50 cents is rounded up.
#[test]
fn a_w2_goes_on_in_another_record_and_others_on_another_copy() {
    let mut with: Reply = serde_json::from_str(&saved(TWO_JOBS_2025)).unwrap();
    let w2s = with["household"]["w2s"]["items"].as_array_mut().unwrap();
    let codes = [
        ("D", "1.49"),
        ("DD", "2.50"),
        ("C", "3"),
        ("DD", "4"),
        ("C", "5"),
        ("DD", "6"),
    ];
    let codes = codes.iter().enumerate().map(|(number, (code, amount))| {
        serde_json::json!({ "id": format!("c{number}"), "code": code, "amount": amount })
    });
    w2s[0]["coded"]["items"] = codes.collect();
    let mut third = w2s[1].clone();
    third["id"] = "w3".into();
    w2s.push(third);
    let with = with.to_string();
    let status = status(&with, "it2");
    assert_eq!(status["ready"], true, "{status}");
    let pdf = pdf(&with, "it2", "return/r1", false, blank("ny/2025/it2")).unwrap();
    let all = shown(&pdf, "");
    let has = |name: &str, value: &str| all.contains(&(name.to_owned(), value.to_owned()));
    for (name, value) in [
        ("Box_b", "000000001"),
        ("Box_12a", "1"),
        ("12a_code", "D"),
        ("Box_12b", "3"),
        ("12b_code", "DD"),
        ("Box_12d", "4"),
        ("2_Box_b", "000000001"),
        ("2_Box_12a", "5"),
        ("2_12a_code", "C"),
        ("2_Box_12b", "6"),
        ("Copy 2.Box_b", "000000002"),
        ("Copy 2.2_Box_b", "000000002"),
    ] {
        assert!(has(name, value), "{name} {value}: {all:?}");
    }
    // Wages and tax are only on the first record of a W-2, so that nothing counts twice.
    let names = |name: &str| all.iter().any(|(known, _)| known == name);
    for name in [
        "2_Box_1",
        "2_Box_16a",
        "2_Box_17a",
        "2_Box_18a",
        "2_Box_12c",
    ] {
        assert!(!names(name), "{name}");
    }
    assert_eq!(shown(&pdf, "Copy 3.").len(), 0);
    // Both W-2s on the second copy are the same but for their id.
    let second = shown(&pdf, "Copy 2.");
    let (below, above): (Vec<_>, Vec<_>) = second
        .into_iter()
        .partition(|(name, _)| name.starts_with('2'));
    let below = below
        .into_iter()
        .map(|(name, value)| (name.replacen("2_", "", 1).replacen("2 ", "", 1), value));
    let mut below: Vec<_> = below.collect();
    below.sort();
    assert_eq!(below, above);
    assert!(above.len() > 5, "{above:?}");
}

/// The amounts are invented. Schedule 62-WH's instructions put the first four forms on page 1, and
/// the others on page 2 with "1099" beside them.
#[test]
fn massachusetts_lists_each_1099_and_goes_on_overleaf() {
    let case = include_str!("../../../cases/us-ma-2025-couple-retired-exempt-pension.json");
    let with = |pensions: usize, unemployment: usize| {
        let mut with: Reply = serde_json::from_str(&saved(case)).unwrap();
        let household = &mut with["household"];
        let forms = household["retirement_forms"]["items"]
            .as_array_mut()
            .unwrap();
        // The first has no Massachusetts tax withheld.
        let last = forms.pop().unwrap();
        forms.truncate(1);
        forms.extend((1..=pensions).map(|number| {
            let mut form = last.clone();
            form["id"] = format!("p{number}").into();
            form["payer"] = format!("Pension {number}").into();
            form["states"]["items"][0]["withheld"] = format!("{number}00").into();
            form
        }));
        let forms = (0..=unemployment).map(|number| {
            serde_json::json!({
                "id": format!("u{number}"), "owner": "p1",
                "payer": format!("Unemployment {number}"), "payer_id": "00-0000071",
                "compensation": "1000", "federal_withheld": null,
                "state": "MA", "state_withheld": format!("{number}"),
                "adjusted": false, "special": false
            })
        });
        household["unemployment_forms"] =
            serde_json::json!({ "complete": true, "items": forms.collect::<Vec<_>>() });
        with
    };
    let row = |saved: &Reply, number: usize| {
        let tax = "Massachusetts personal income tax withheld";
        let names = match number {
            1..=4 => ["a Payer name", "b Payer ID number", &format!("c {tax}")]
                .map(|name| format!("Part 1, line {number}{name}")),
            _ => [
                "a Massachusetts source",
                "b Payer name",
                &format!("d {tax}"),
            ]
            .map(|name| format!("{}{name}", number - 4)),
        };
        let names = names.each_ref().map(String::as_str);
        texts(saved, "ma/2025/sch62wh", &names)
    };
    let empty = ["", "", ""];

    // The one with nothing withheld takes no row, and neither does the first pension.
    let four = with(3, 1);
    assert_eq!(row(&four, 1), ["Pension 1", "000000043", "100"]);
    assert_eq!(row(&four, 3), ["Pension 3", "000000043", "300"]);
    assert_eq!(row(&four, 4), ["Unemployment 1", "000000071", "1"]);
    assert_eq!(row(&four, 5), empty);
    assert_eq!(notes(&four, "sch62wh"), Vec::<String>::new());

    let more = with(5, 2);
    assert_eq!(row(&more, 4), ["Pension 4", "000000043", "400"]);
    assert_eq!(row(&more, 5), ["1099", "Pension 5", "500"]);
    assert_eq!(row(&more, 6), ["1099", "Unemployment 1", "1"]);
    assert_eq!(row(&more, 7), ["1099", "Unemployment 2", "2"]);
    assert_eq!(row(&more, 8), empty);
    assert!(notes(&more, "sch62wh")[0].contains("line 15a"));
    let total = "Part 1, line 5 Total Massachusetts personal income tax withheld from Form(s) 1099, or Form(s) PWH-WA. Add all amounts in column c and enter here. See instructions";
    assert_eq!(texts(&more, "ma/2025/sch62wh", &[total]), ["1503"]);

    let blank = blank("ma/2025/sch62wh");
    let make = |saved: &Reply| pdf(&saved.to_string(), "sch62wh", "return/r1", false, blank);
    // Every row, and one more on another copy.
    let full = make(&with(16, 2)).unwrap();
    assert_eq!(shown(&full, "Copy 2.").len(), 0);
    let over = make(&with(17, 2)).unwrap();
    let second = shown(&over, "Copy 2.");
    assert!(second.contains(&("Part 1, line 1a Payer name".into(), "Unemployment 2".into())));
}

/// A form that is ready can always be made, whatever was typed.
#[test]
fn any_text_is_written_or_reported() {
    let with_label = |year: u16, label: &str| {
        let case = match year {
            2023 => include_str!("../../../cases/us-ny-2023-city-two-jobs.json"),
            2024 => include_str!("../../../cases/us-ny-2024-city-two-jobs.json"),
            _ => TWO_JOBS_2025,
        };
        let mut with: Reply = serde_json::from_str(&saved(case)).unwrap();
        with["household"]["w2s"]["items"][0]["other"]["items"] = serde_json::json!([
            { "id": "o1", "kind": "FamilyLeaveInsurance", "label": label, "amount": "9.00" }
        ]);
        with.to_string()
    };
    let widest = "W".repeat(20);
    for year in [2023, 2024, 2025] {
        let make = |saved: &str| {
            let blank = blank(&format!("ny/{year}/it2"));
            pdf(saved, "it2", "return/r1", false, blank)
        };
        for (label, written) in [
            ("NY PAID FAMILY LEAVE", "NY PAID FAMILY LEAVE"),
            (widest.as_str(), widest.as_str()),
            ("NY PFL \u{2013} EE\u{2019}S", "NY PFL - EE'S"),
        ] {
            let with = with_label(year, label);
            assert_eq!(status(&with, "it2")["ready"], true, "{year} {label}");
            let all = shown(&make(&with).unwrap(), "");
            assert!(
                all.iter().any(|(_, text)| text == written),
                "{year} {label}"
            );
        }
        for (label, problem) in [
            ("NEW YORK PAID FAMILY LEAVE", "so shorten it"),
            ("\u{4e00}", "so type it another way"),
        ] {
            let with = with_label(year, label);
            let status = status(&with, "it2");
            assert_eq!(status["ready"], false, "{year} {label}");
            assert!(status.to_string().contains(problem), "{status}");
            assert!(make(&with).is_err());
        }
    }

    let case = include_str!("../../../cases/us-ny-2024-retired-four-withheld-1099rs.json");
    let mut with: Reply = serde_json::from_str(&saved(case)).unwrap();
    for form in with["household"]["retirement_forms"]["items"]
        .as_array_mut()
        .unwrap()
    {
        form["payer"] = "W".repeat(65).into();
    }
    let with = with.to_string();
    assert_eq!(status(&with, "it1099r")["ready"], true);
    pdf(
        &with,
        "it1099r",
        "return/r1",
        false,
        blank("ny/2024/it1099r"),
    )
    .unwrap();
}

/// What these cases say each record shows, and that a 1099-R without New York tax has none.
#[test]
fn records_match_the_cases() {
    let retired = include_str!("../../../cases/us-ny-2024-retired-four-withheld-1099rs.json");
    let couple = include_str!("../../../cases/us-ny-2025-couple-city-three-w2s.json");
    let retired = saved(retired);
    let pdf_of = |saved: &str, form: &str, path: &str| {
        shown(
            &pdf(saved, form, "return/r1", false, blank(path)).unwrap(),
            "",
        )
    };
    let shows = |all: &[(String, String)], names: [&str; 3]| {
        names.map(|name| {
            let found = all.iter().find(|(known, _)| known == name);
            found.map_or("", |(_, value)| value).parse().unwrap_or(0)
        })
    };
    let all = pdf_of(&retired, "it1099r", "ny/2024/it1099r");
    for (names, expected) in [
        (
            ["Box 1 Dollar", "Box 2a Dollar", "Box 12a Dollar"],
            [8_201, 8_201, 206],
        ),
        (
            ["Box 1 Dollar2", "Box 2a Dollar2", "Box 12a Dollar2"],
            [14_310, 14_310, 312],
        ),
        (
            ["Box 1 Dollar3", "Box 2a Dollar3", "Box 12a Dollar3"],
            [9_641, 8_875, 199],
        ),
        (
            [
                "Copy 2.Box 1 Dollar",
                "Copy 2.Box 2a Dollar",
                "Copy 2.Box 12a Dollar",
            ],
            [6_425, 6_425, 160],
        ),
        (
            [
                "Copy 2.Box 1 Dollar2",
                "Copy 2.Box 2a Dollar2",
                "Copy 2.Box 12a Dollar2",
            ],
            [0; 3],
        ),
    ] {
        assert_eq!(shows(&all, names), expected, "{names:?}");
    }
    let all = pdf_of(&saved(couple), "it2", "ny/2025/it2");
    for (names, expected) in [
        (["Box_1", "Box_17a", "Box_19a"], [48_210, 1_905, 1_403]),
        (["Box_12a", "Box_12b", "Box_12c"], [85, 2_401, 1_250]),
        (["Box_12d", "Box_14a", "Box_14b"], [9_316, 30, 187]),
        (["2_Box_12a", "2_Box_12b", "2_Box_1"], [641, 215, 0]),
        (
            ["Copy 2.Box_1", "Copy 2.Box_17a", "Copy 2.Box_18a"],
            [9_876, 311, 9_876],
        ),
        (
            ["Copy 2.2_Box_16a", "Copy 2.2_Box_18a", "Copy 2.2_Box_19a"],
            [39_421, 39_105, 1_121],
        ),
    ] {
        assert_eq!(shows(&all, names), expected, "{names:?}");
    }

    // The same without tax withheld from the first one.
    let mut without: Reply = serde_json::from_str(&retired).unwrap();
    let forms = &mut without["household"]["retirement_forms"]["items"];
    forms[0]["states"]["items"][0]["withheld"] = Reply::Null;
    let all = pdf_of(&without.to_string(), "it1099r", "ny/2024/it1099r");
    let first = ["Box 1 Dollar", "Box 2a Dollar", "Box 12a Dollar"];
    assert_eq!(shows(&all, first), [14_310, 14_310, 312]);
}

#[test]
fn a_spouse_and_a_whole_form_can_be_left_out() {
    let person = |number: u8| {
        format!(
            r#"{{"label": "1", "fact": "facts.person.birth_date", "person": {number}, "field": "a", "format": "date"}}"#
        )
    };
    assert_eq!(place(&person(1), "").copies[0].len(), 1);
    let nobody = place(&person(2), "");
    assert!(nobody.copies[0].is_empty() && nobody.is_ready());

    let needed = |fact: &str| place(&person(1), &format!(r#", "needed_if": "{fact}""#));
    let left_out = needed("facts.had_foreign_account");
    assert_eq!(
        (left_out.needed, left_out.copies.concat().len()),
        (Some(false), 0)
    );
    let filed = needed("ny.city.resident");
    assert_eq!((filed.needed, filed.copies[0].len()), (Some(true), 1));
    assert_eq!(needed("us.agi").needed, None);
}

/// Which forms a case needs, and that each has every amount that the blind-worked case expects on
/// each line that the map has for it.
fn check_case(name: &str, case: &str, needed: &str) {
    let saved = saved(case);
    let case: Reply = serde_json::from_str(case).unwrap();
    let year = case["year"].as_u64().unwrap();
    let expected = case["expect"].as_array().unwrap();
    let people = &case["household"]["returns"][0]["people"];
    let mut checked = 0;
    let reply: Reply = serde_json::from_str(&forms(&saved).unwrap()).unwrap();
    let results: Reply = serde_json::from_str(&crate::api::evaluate(&saved).unwrap()).unwrap();
    let mut found = Vec::new();
    for status in reply["forms"].as_array().unwrap() {
        let form = status["form"].as_str().unwrap();
        let agency = status["agency"].as_str().unwrap();
        if agency == "ma" {
            continue;
        }
        let making = |draft, blank| pdf(&saved, form, "return/r1", draft, blank);
        if status["needed"] == false {
            assert_eq!(status["ready"], false, "{name} {form}");
            continue;
        }
        found.push(form);
        if NAMED_ONLY.contains(&form) {
            assert_eq!(status["ready"], false);
            assert_eq!(status["pdf"], Reply::Null);
            let error = making(true, b"").unwrap_err();
            assert!(error.contains("we can't fill in Form"), "{error}");
            continue;
        }
        assert_eq!(status["ready"], true, "{name} {status}");
        let path = format!("{agency}/{year}/{form}");
        let filled = fields(&making(false, blank(&path)).unwrap()).unwrap();
        let (.., map) = BLANKS.iter().find(|(known, ..)| *known == path).unwrap();
        let map: Reply = serde_json::from_str(map).unwrap();
        let lines = map["lines"].as_array().unwrap().iter();
        // What has no field of its own can't be looked up.
        for line in lines.filter(|line| !line["field"].is_object()) {
            // Such as the spouse's column, for someone who files alone.
            let status = &case["household"]["returns"][0]["filing_status"];
            let codes = line["only"]["codes"].as_array();
            if line["only"]["fact"] == "facts.filing_status" && !codes.unwrap().contains(status) {
                continue;
            }
            // Someone who isn't on the return has no expected answers.
            let of = line["person"].as_u64().map(|person| {
                let id = &people[usize::try_from(person).unwrap() - 1];
                format!("person/{}", id.as_str().unwrap_or_default())
            });
            let answers = (expected.iter())
                .filter(|e| e["fact"] == line["fact"])
                .filter(|e| of.as_ref().is_none_or(|of| e["of"] == **of));
            let lines = match &line["field"] {
                Reply::Array(rows) => rows.clone(),
                field => vec![field.clone()],
            };
            // The case may not expect the amount that decides whether the line is blank.
            let without = line["blank_unless"].as_str().is_some_and(|other| {
                let zero: [Reply; 3] = ["0".into(), "0.00".into(), false.into()];
                let mut results = results["results"].as_array().unwrap().iter();
                results.any(|result| result["fact"] == other && zero.contains(&result["value"]))
            });
            for (answer, field) in answers.zip(lines) {
                let put = match (&answer["value"], line["format"].as_str().unwrap()) {
                    (Reply::String(amount), "dollars") => {
                        let beside =
                            |e: &Reply| e["fact"] == line["but_zero_beside"] && e["value"] != "0";
                        let blank = amount == "0"
                            && line["blank_if_zero"] == true
                            && !expected.iter().any(beside)
                            || without;
                        (!blank).then(|| Put::Text(amount.clone()))
                    }
                    // Such as how many steps income is over a limit.
                    (Reply::String(number), "text")
                        if line["says"].is_null() && line["character"].is_null() =>
                    {
                        (!without).then(|| Put::Text(number.clone()))
                    }
                    (answer, "check") if *answer == line["when"] => {
                        (!without).then(|| Put::Check(line["box"].as_str().unwrap().into()))
                    }
                    _ => continue,
                };
                let on_form = &filled[field.as_str().unwrap()].value;
                assert_eq!(*on_form, put, "{name} {form} {}", line["label"]);
                checked += 1;
            }
        }
    }
    assert!(checked > 30, "{name} only had {checked}");
    assert_eq!(found.join(" "), needed, "{name}");
}

macro_rules! check_cases {
    ($($case:literal: $needed:literal)+) => {$(
        let case = include_str!(concat!("../../../cases/us-ny-", $case, ".json"));
        check_case($case, case, $needed);
    )+};
}

#[test]
fn a_return_has_the_forms_it_needs_in_2023() {
    check_cases! {
        "2023-city-two-jobs": "f1040 it201 it2"
        "2023-city-earned-income-credit": "f1040 it201 it215 it2"
        "2023-hsa-only-paid-medical-bills": "f1040 f8889 it201 it1099r"
        "2023-city-household-credit": "f1040 it201 it2"
        "2023-city-rollover-and-early-pension": "f1040 it201 it2"
        "2023-city-savings-penalties": "f1040 f1040s1 f1040sb it201 it2"
        "2023-city-w2-and-withheld-pension": "f1040 it201 it2 it1099r"
        "2023-couple-city-dividends-over-250000": "f1040 f1040s2 f1040s3 f1040sb f8995 f8960 it201 it2"
        "2023-couple-city-student-loans-phase-out": "f1040 f1040s1 it201 it2"
        "2023-couple-homeowners": "f1040 f1040sa it201 it196 it2"
        "2023-dividends-form-8995-a": "f1040 f1040s2 f1040sb f8995a f8959 f8960 it201 it2"
        "2023-excess-social-security-two-employers": "f1040 f1040s3 it201 it2"
        "2023-minimum-tax-while-itemizing": "f1040 f1040s2 f1040s3 f1040sa f1040sb f6251 f8995a f8960 it201 it196 it2"
        "2023-retired-couple-iras-and-pensions": "f1040 f1040sb it201 it1099r"
        "2023-retired-medical-costs": "f1040 f1040sa f1040sb it201 it196 it1099r"
        "2023-couple-over-child-credit-limit": "f1040 f1040s8 it201 it213 it2"
        "2023-couple-city-seven-children-low-income": "f1040 f1040sei f1040s8 it201 it213 it215 it2"
        "2023-couple-one-works-in-connecticut": "f1040 f1040s1 it201 it112r it2"
        "2023-couple-childcare-five-children": "f1040 f1040s3 f2441 f1040s8 it201 it213 it216 it2"
    }
}

#[test]
fn a_return_has_the_forms_it_needs_in_2024() {
    check_cases! {
        "2024-city-government-pension": "f1040 it201 it2"
        "2024-city-unemployment-and-student-loan": "f1040 f1040s1 it201 it2"
        "2024-couple-index-funds": "f1040 f1040s3 f1040sb f8995 it201 it2"
        "2024-couple-excess-social-security-one-spouse": "f1040 f1040s3 it201 it2"
        "2024-early-withdrawal": "f1040 f1040s2 it201 it2"
        "2024-high-income-old-mortgage": "f1040 f1040s2 f1040sa f1040sb f8959 f8960 it201 it196 it2"
        "2024-investment-tax-savings-penalty": "f1040 f1040s1 f1040s2 f1040sb f8959 f8960 it201 it2"
        "2024-retired-four-withheld-1099rs": "f1040 it201 it1099r"
        "2024-student-loan-phased-out": "f1040 it201 it2"
        "2024-upstate-couple-earned-income-credit": "f1040 f1040s1 it201 it215 it2"
        "2024-upstate-treasury-fund-dividends": "f1040 it201 it2"
        "2024-union-dues-over-the-floor": "f1040 it201 it196 it2"
        "2024-head-of-household-city-all-credits": "f1040 f1040sei f1040s8 it201 it213 it215 it2"
        "2024-couple-payroll-tax-sets-child-credit": "f1040 f1040sb f1040s8 it201 it213 it2"
        "2024-single-graduate-school-income-in-range": "f1040 f1040s3 f8863 it201 it2"
        "2024-city-savers-credit-with-ira-deduction": "f1040 f1040s1 f1040s3 f8880 it201 it2"
        "2024-couple-iras-one-work-plan": "f1040 f1040s1 it201 it2"
        "2024-head-of-household-grown-child-24": "f1040 f1040s8 it201 it2"
        "2024-single-city-two-children": "f1040 f1040sei f1040s8 it201 it213 it215 it2"
        "2024-head-of-household-low-income-works-in-new-jersey": "f1040 f1040s1 f1040sei f1040s8 it201 it112r it213 it215 it2"
        "2024-head-of-household-city-childcare-refunded": "f1040 f1040s3 f2441 f1040sei f1040s8 it201 it213 it215 it216 it2"
    }
}

#[test]
fn a_return_has_the_forms_it_needs_in_2025() {
    check_cases! {
        "2025-benefits-penalty-and-student-loan": "f1040 f1040s1 it201 it2"
        "2025-city-itemizes-federal-only": "f1040 f1040s2 f1040sa f1040sb f8959 f8960 it201 it2"
        "2025-couple-city-tax-limit-shrinks": "f1040 f1040s2 f1040sa f1040sb f8995a f8959 f8960 it201 it196 it2"
        "2025-couple-city-three-w2s": "f1040 it201 it2"
        "2025-couple-early-ira": "f1040 f1040s2 it201 it2"
        "2025-dividends-minimum-tax": "f1040 f1040s2 f1040s3 f1040sb f6251 f8995a f8960 it201 it2"
        "2025-earned-income-credit-without-valid-ssn": "f1040 it201 it2"
        "2025-ira-rollover-to-plan": "f1040 it201 it2"
        "2025-older-couple-itemizes": "f1040 f1040s1a f1040sa f1040sb f8995 it201 it196 it1099r"
        "2025-retired-couple-dividends": "f1040 f1040s1a f1040s3 f1040sb f8995 it201"
        "2025-roth-and-ira": "f1040 f1040s1a f1040sb it201 it1099r"
        "2025-single-senior-deduction-phase-out": "f1040 f1040s1a f1040sb it201 it2"
        "2025-student-loan-phase-out": "f1040 f1040s1 it201 it2"
        "2025-head-of-household-city-tax-eliminated": "f1040 f1040sei f1040s8 it201 it213 it215 it270 it2"
        "2025-couple-city-tax-partly-eliminated": "f1040 f1040sei f1040s8 it201 it213 it215 it270 it2"
        "2025-couple-city-children-around-4-and-17": "f1040 f1040s8 it201 it213 it2"
        "2025-head-of-household-city-seven-children": "f1040 f1040sei f1040s8 it201 it213 it215 it2"
        "2025-couple-hsa-family-plan-shared-limit": "f1040 f1040s1 f8889 it201 it2"
        "2025-ira-and-student-loan-both-reduced": "f1040 f1040s1 f8606 it201 it2"
        "2025-single-65-tips-and-car-loan": "f1040 f1040s1a f1040sb it201 it2"
        "2025-couple-overtime-without-work-ssn": "f1040 f1040s1a f1040sb it201 it2"
        "2025-couple-car-loan-at-maximum-over-limit": "f1040 f1040s1a f1040sb it201 it2 it1099r"
        "2025-couple-tips-at-maximum-overtime-over-limits": "f1040 f1040s1a f1040s2 f1040sa f1040sb f8959 f8960 it201 it2"
        "2025-couple-childcare-one-over-150000": "f1040 f1040s3 f2441 f1040s8 it201 it213 it216 it2"
        "2025-city-single-job-in-new-jersey": "f1040 it201 it112r it2"
        "2025-single-taxed-by-three-states": "f1040 f1040s1 it201 it112r it2"
        "2025-single-parent-city-childcare-and-tax-elimination": "f1040 f1040s3 f2441 f1040sei f1040s8 it201 it213 it215 it216 it270 it2"
    }
}

/// The parts of a schedule that a case's expected amounts don't name.
#[test]
fn schedule_b_lists_each_payer() {
    let case = include_str!("../../../cases/us-ny-2025-older-couple-itemizes.json");
    let expected = [
        ("1.Line1_ReadOrder.f1_03", "Invented Savings Bank"), // 1
        ("1.f1_04", "6110"),
        ("1.f1_31", "6110"),                                 // 2
        ("1.f1_33", "6110"),                                 // 4
        ("1.ReadOrderControl.f1_34", "Invented Index Fund"), // 5
        ("1.f1_35", "18241"),
        ("1.f1_64", "18241"),                      // 6
        ("1.TagcorrectingSubform.c1_1[1]", "X 2"), // 7a, No
        ("1.c1_3[1]", "X 2"),                      // 8, No
    ];
    check(case, "us/2025/f1040sb", &expected);
}

/// Checks what is in some of the fields of a finished form. An empty value is a blank field.
fn shows(case: &str, path: &str, expected: &[(&str, &str)]) {
    let form = path.rsplit('/').next().unwrap();
    let made = pdf(&saved(case), form, "return/r1", false, blank(path)).unwrap();
    let filled = fields(&made).unwrap();
    for (name, value) in expected {
        let put = match value.strip_prefix("X ") {
            Some(mark) => Some(Put::Check(mark.into())),
            None => (!value.is_empty()).then(|| Put::Text((*value).into())),
        };
        assert_eq!(filled[*name].value, put, "{path} {name}");
    }
}

/// The amounts are the ones that were worked out by hand.
#[test]
fn children_go_on_form_1040_and_schedule_8812() {
    macro_rules! at {
        ($page:literal, $name:literal) => {
            concat!("topmostSubform[0].Page", $page, "[0].", $name, "[0]")
        };
    }
    let seven = include_str!("../../../cases/us-2025-couple-seven-children-refund.json");
    let lines = [
        (at!(1, "f1_9"), "7"),
        (at!(1, "f1_10"), "15400"),
        (at!(1, "f1_18"), "3984"),
        (at!(1, "f1_19"), "3984"),
        (at!(2, "f2_2"), "11416"),
        (at!(2, "f2_4"), "11900"),
        (at!(2, "f2_5"), "11416"),
        (at!(2, "f2_6"), "68675"),
        (at!(2, "f2_8"), "66175"),
        (at!(2, "f2_9"), "9926"),
        (at!(2, "f2_10"), "5254"),
        (at!(2, "f2_12"), "5254"),
        (at!(2, "f2_13"), "0"),
        (at!(2, "f2_14"), "5254"),
        (at!(2, "f2_15"), "9926"),
        (at!(2, "f2_16"), "9926"),
    ];
    shows(seven, "us/2025/f1040s8", &lines);
    let lines = [
        (at!(1, "Dependents_ReadOrder[0].c1_11"), "X 1"),
        (
            at!(1, "Table_Dependents[0].Row7[0].Dependent4[0].c1_31"),
            "X 1",
        ),
        (at!(2, "f2_11"), "3984"),
        (at!(2, "f2_12"), ""),
        (at!(2, "f2_13"), "3984"),
        (at!(2, "f2_24"), "9926"),
    ];
    shows(seven, "us/2025/f1040", &lines);

    let four = include_str!("../../../cases/us-2023-couple-refund-from-payroll-tax.json");
    let lines = [
        (at!(1, "f1_18"), "3803"),
        (at!(2, "f2_1"), "2697"),
        (at!(2, "f2_3"), "4800"),
        (at!(2, "f2_7"), "1680"),
        (at!(2, "f2_8"), "252"),
        (at!(2, "f2_9"), "320"),
        (at!(2, "f2_14"), "320"),
        (at!(2, "f2_15"), "320"),
    ];
    shows(four, "us/2023/f1040s8", &lines);
    // Line 8 is only what is on this schedule. The credits for children are on another one.
    shows(four, "us/2023/f1040s3", &[(at!(1, "f1_26"), "38")]);
    let lines = [
        (at!(1, "Dependents_ReadOrder[0].c1_12"), ""),
        (at!(2, "f2_05"), "3803"),
        (at!(2, "f2_06"), "38"),
        (at!(2, "f2_07"), "3841"),
        (at!(2, "f2_17"), "320"),
    ];
    shows(four, "us/2023/f1040", &lines);

    // Nothing is refunded, so page 2 stops after its first line.
    let three = include_str!("../../../cases/us-2023-couple-three-children.json");
    let lines = [
        (at!(1, "f1_12"), "500"),
        (at!(2, "f2_1"), "0"),
        (at!(2, "f2_3"), ""),
        (at!(2, "f2_8"), ""),
        (at!(2, "f2_15"), "0"),
    ];
    shows(three, "us/2023/f1040s8", &lines);
}

/// The PDF's names for the boxes on lines 2 to 4 of Form IT-215 are one line off, so these are the
/// boxes that the printed lines have. The state adds nothing here, and the city does.
#[test]
fn the_forms_that_claim_earned_income_credits() {
    let city = include_str!("../../../cases/us-ny-2023-city-earned-income-credit.json");
    let expected = [
        ("Line 1", "X Yes"),
        ("Line 1a", "X No"), // 2
        ("Line 2", "X No"),  // 3
        ("Line 3", "X No"),  // 4
        ("Line 5", "X No"),
        ("6 dollars15", "15612"),
        ("9 dollars15", "16125"),
        ("10 dollars15", "116"),
        ("12 dollars15", "35"),
        ("15 dollars15", "45"),
        ("16 dollars15", "0"),
        ("27 dollars15", "27"),
    ];
    shows(city, "ny/2023/it215", &expected);
    let boston = include_str!("../../../cases/us-ma-2025-earned-income-credit.json");
    let expected = [
        (
            "line 43b. Amount of earned income credit from U.S. return",
            "201",
        ),
        (
            "line 43c. percentage of federal earned income credit allowed. see instructions",
            ".40",
        ),
        (
            "line 43. line 43b multiplied by percentage in line 43c",
            "80",
        ),
        (
            "line 48. Total Refundable Credits. Add lines 43 through 47",
            "80",
        ),
    ];
    shows(boston, "ma/2025/form1", &expected);
}

/// What is drawn on the extra page for line 28 of Form IT-201 and line 6a of Schedule B. The amounts
/// are from the cases, and dividends are on line 3 of Form IT-201.
#[test]
fn bond_income_is_broken_down_on_its_own_page() {
    let new_york = include_str!("../../../cases/us-ny-2024-upstate-treasury-fund-dividends.json");
    let massachusetts = include_str!("../../../cases/us-ma-2025-treasury-fund-dividends.json");
    for (case, path, page, rows) in [
        (
            new_york,
            "ny/2024/it201",
            5,
            [("Line 2, ", "641"), ("Line 3, ", "416"), ("Total ", "1056")],
        ),
        (
            massachusetts,
            "ma/2025/schb",
            3,
            [("Interest ", "250"), ("Exempt ", "380"), ("Total ", "631")],
        ),
    ] {
        let form = path.rsplit('/').next().unwrap();
        let made = pdf(&saved(case), form, "return/r1", false, blank(path)).unwrap();
        let text = lopdf::Document::load_mem(&made).unwrap();
        let text = text.extract_text(&[page]).unwrap();
        let mut lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
        for (says, amount) in rows {
            assert!(lines.any(|line| line.starts_with(says)), "{says}: {text}");
            assert_eq!(lines.next(), Some(amount), "{says}: {text}");
        }
    }
}

/// Each agency's return is one file, with only the forms that the return needs.
#[test]
fn a_return_is_one_file_for_each_agency() {
    let owes = include_str!("../../../cases/us-ny-2023-city-two-jobs.json");
    let refund = include_str!("../../../cases/us-ny-2025-couple-city-three-w2s.json");
    let retired = include_str!("../../../cases/us-ny-2024-retired-four-withheld-1099rs.json");
    for (case, year, agency, names, pages) in [
        (owes, 2023, "us", "f1040", 2),
        (owes, 2023, "ny", "it201 it2", 6),
        (refund, 2025, "ny", "it201 it2", 8),
        (retired, 2024, "ny", "it201 it1099r", 8),
    ] {
        let saved = saved(case);
        let bound = |names: &str, draft| {
            let blanks: Vec<_> = (names.split(' '))
                .map(|name| (name.to_owned(), blank(&format!("{agency}/{year}/{name}"))))
                .collect();
            package(&saved, agency, "return/r1", draft, &blanks)
        };
        let pdf = bound(names, false).unwrap();
        assert_eq!(title(&pdf).unwrap().1, pages, "{year} {agency}");
        assert_eq!(
            bound(names, true).map(|draft| title(&draft).unwrap().1),
            Ok(pages)
        );
        assert!(fields(&pdf).is_err(), "nothing can be edited");
        let error = package(&saved, agency, "return/r1", false, &[]).unwrap_err();
        assert!(error.contains("is missing"), "{error}");
    }

    // Until everything is known there is only a draft.
    let mut unfinished: Reply = serde_json::from_str(&saved(owes)).unwrap();
    let person = &mut unfinished["household"]["people"][0];
    person.as_object_mut().unwrap().remove("birth_date");
    let unfinished = unfinished.to_string();
    let blanks = [("f1040".to_owned(), blank("us/2023/f1040"))];
    assert!(package(&unfinished, "us", "return/r1", false, &blanks).is_err());
    assert!(package(&unfinished, "us", "return/r1", true, &blanks).is_ok());
    let filing = filing(&unfinished, "us");
    assert_eq!(
        (&filing["ready"], &filing["owed"]),
        (&false.into(), &Reply::Null)
    );
    assert_eq!(filing["steps"], serde_json::json!([]));
}

fn filing(saved: &str, agency: &str) -> Reply {
    let reply: Reply = serde_json::from_str(&forms(saved).unwrap()).unwrap();
    let mut filings = reply["filings"].as_array().unwrap().iter();
    let found = filings.find(|filing| filing["agency"] == agency);
    found.unwrap().clone()
}

#[test]
fn the_steps_are_the_ones_that_apply() {
    let titles = |case: &str, agency: &str| -> Vec<String> {
        let filing = filing(&saved(case), agency);
        assert_eq!(filing["ready"], true);
        let steps = filing["steps"].as_array().unwrap().iter();
        steps
            .map(|step| step["title"].as_str().unwrap().to_owned())
            .collect()
    };
    let has = |titles: &[String], title: &str| titles.iter().any(|known| known == title);
    let owes = titles(
        include_str!("../../../cases/us-ny-2023-city-two-jobs.json"),
        "ny",
    );
    assert!(has(&owes, "Pay what you owe") && has(&owes, "Leave out your W-2s"));
    assert!(!has(&owes, "Leave out your 1099-Rs") && !has(&owes, "Add some 1099-Gs"));
    let retired = titles(
        include_str!("../../../cases/us-ny-2024-retired-four-withheld-1099rs.json"),
        "us",
    );
    assert!(has(&retired, "Attach some 1099-Rs"));
    assert!(!has(&retired, "Pay what you owe") && !has(&retired, "Attach your W-2s"));
    // Only the parent who claims a child with the form has to attach it.
    let claims = titles(
        include_str!("../../../cases/us-ny-2023-single-son-of-17-released-on-form-8332.json"),
        "us",
    );
    assert!(has(&claims, "Attach Form 8332"));
    let lives_there = titles(
        include_str!("../../../cases/us-ny-2024-head-of-household-daughter-there-8-months.json"),
        "us",
    );
    assert!(!has(&lives_there, "Attach Form 8332"));
}

// Massachusetts wants the form for its family credit (TIR 24-4).
#[test]
fn massachusetts_gets_a_copy_of_form_8332_for_the_family_credit() {
    let asks = |case: &str| {
        let steps = filing(&saved(case), "ma")["steps"].to_string();
        steps.contains("Add Form 8332")
    };
    assert!(asks(include_str!(
        "../../../cases/us-ma-2024-single-daughter-of-8-released-by-other-parent.json"
    )));
    assert!(!asks(include_str!(
        "../../../cases/us-ma-2024-head-of-household-daughter-claimed-by-other-parent.json"
    )));
    assert!(!asks(include_str!(
        "../../../cases/us-ma-2024-head-of-household-at-no-tax-limit.json"
    )));
}

/// Each state is in the list of federal addresses once. New York's is the same for everyone.
#[test]
fn everyone_has_an_address_or_is_told_where_to_look() {
    for year in [2023, 2024, 2025] {
        let federal = crate::forms::filing("us", year).unwrap();
        let states = federal.addresses.iter().flat_map(|address| &address.states);
        let mut states: Vec<_> = states.collect();
        states.sort();
        let all = states.len();
        states.dedup();
        assert_eq!((all, states.len()), (51, 51), "{year}");
        // The state we prepare returns for has both.
        let mut addresses = federal.addresses.iter();
        let ours = addresses.find(|address| address.states.contains(&"NY".into()));
        let ours = ours.unwrap();
        assert!(ours.with_payment.is_some() && ours.without_payment.is_some());
        let state = crate::forms::filing("ny", year).unwrap();
        assert_eq!(state.addresses.len(), 1);
        assert!(state.addresses[0].states.is_empty());
    }
}

/// A finished return, with invented details about the people on it. None of these numbers is real:
/// no Social Security number starts with 9.
fn with_details(case: &str) -> Reply {
    let mut saved: Reply = serde_json::from_str(&saved(case)).unwrap();
    let household = &mut saved["household"];
    for (at, details) in [
        ["Maria", "Q", "Example", "900-00-0001", "Baker"],
        ["Sam", "", "Example-Sample", "900 00 0002", "Teacher"],
    ]
    .iter()
    .enumerate()
    {
        let names = [
            "first_name",
            "middle_initial",
            "last_name",
            "social_security_number",
            "occupation",
        ];
        if let Some(person) = household["people"].get_mut(at) {
            for (name, detail) in names.iter().zip(details) {
                person[format!("identity.{name}")] = (*detail).into();
            }
        }
    }
    for (name, detail) in [
        ("contact.street", "1 Invented Street"),
        ("contact.city", "Brooklyn"),
        ("contact.state", "NY"),
        ("contact.zip_code", "11201"),
        ("contact.phone", "(212) 555-0100"),
        ("contact.email", "sam@example.com"),
        ("refund.routing_number", "011111111"),
        ("refund.account_number", "12-3456"),
        ("refund.account_kind", "personal_savings"),
        ("new_york.county", "Kings"),
        ("new_york.school_district", "Brooklyn"),
        ("new_york.school_district_code", "068"),
    ] {
        household["returns"][0][name] = detail.into();
    }
    saved
}

/// The amounts are invented. New York's box has room for 30 characters, and its instructions ask for a
/// list on a separate sheet when that isn't enough.
#[test]
fn a_long_list_of_adjustments_goes_on_its_own_sheet() {
    let case = include_str!("../../../cases/us-ny-2025-ira-and-student-loan-both-reduced.json");
    let mut saved = with_details(case);
    let household = &mut saved["household"];
    household["returns"][0]["had_hsa"] = true.into();
    let person = &mut household["people"][0];
    person["hsa_contributions"] = "1000".into();
    person["hsa_coverage"] = "JustMe".into();
    person["hsa_withdrawals"] = "0".into();
    person["has_unusual_hsa"] = false.into();
    let status = status(&saved.to_string(), "it201");
    assert_eq!(status["ready"], true, "{status}");
    let notes = notes(&saved, "it201");
    let sheet = notes.iter().find(|note| note.contains("separate sheet"));
    assert!(
        sheet.is_some_and(|note| note.contains("HSA 1000")),
        "{notes:?}"
    );
}

/// The case has the amounts, and says where each comes from.
#[test]
fn each_spouse_has_their_own_form_8889() {
    let case = include_str!("../../../cases/us-ny-2025-couple-hsa-family-plan-shared-limit.json");
    let saved = with_details(case).to_string();
    let path = "us/2025/f8889";
    let filled = pdf(&saved, "f8889", "return/r1", false, blank(path)).unwrap();
    for (copy, number, rows) in [
        (
            "",
            "900-00-0001",
            [
                "4000", "8550", "8550", "5500", "1000", "6500", "2500", "4000", "4000", "", "",
            ],
        ),
        (
            "Copy 2.",
            "900-00-0002",
            [
                "3050", "8550", "8550", "3050", "", "3050", "", "3050", "3050", "1385", "0",
            ],
        ),
    ] {
        let shown = shown(&filled, &format!("{copy}topmostSubform[0].Page1[0]."));
        let at = |field: &str| {
            let found = shown.iter().find(|(name, _)| name == field);
            found.map_or("", |(_, value)| value.as_str())
        };
        assert_eq!(at("f1_1[0]"), "Maria Q Example & Sam Example-Sample");
        assert_eq!(at("f1_2[0]"), number);
        assert_eq!([at("c1_1[0]"), at("c1_1[1]")], ["", "X 2"]);
        // Lines 2, 3, 5 to 9, 12, 13, 14a and 16.
        let fields = [3, 4, 6, 7, 8, 9, 10, 13, 14, 15, 19];
        assert_eq!(fields.map(|field| at(&format!("f1_{field}[0]"))), rows);
    }
}

#[test]
fn form_2441_shows_who_was_paid_and_for_whom() {
    for (year, case) in [
        (
            2024,
            include_str!("../../../cases/us-2024-couple-childcare-child-turns-13.json"),
        ),
        (
            2025,
            include_str!("../../../cases/us-2025-couple-childcare-two-children.json"),
        ),
    ] {
        let saved = with_details(case);
        let case: Reply = serde_json::from_str(case).unwrap();
        let expected = |fact: &str| {
            let expected = case["expect"].as_array().unwrap();
            let found = expected.iter().find(|line| line["fact"] == fact).unwrap();
            let value = found["value"].to_string();
            value.trim_matches('"').trim_end_matches(".00").to_owned()
        };
        let path = format!("us/{year}/f2441");
        // Line 3 is the first field after the table for line 2.
        let first = if year == 2024 { 30 } else { 27 };
        let page_1 = |fields: &[String]| {
            let names: Vec<_> = fields
                .iter()
                .map(|field| format!("topmostSubform[0].Page1[0].{field}[0]"))
                .collect();
            let names: Vec<_> = names.iter().map(String::as_str).collect();
            texts(&saved, &path, &names)
        };
        let lines: Vec<_> = (first..first + 11).map(|n| format!("f1_{n}")).collect();
        let credit = expected("us.care_credit_before_limit");
        assert_eq!(
            page_1(&lines),
            [
                expected("us.limited_care_costs"),
                expected("us.person.earned_income_for_care"),
                expected("us.person.other_earned_income_for_care"),
                expected("us.care_costs_that_count"),
                expected("us.agi"),
                expected("us.care_credit_percent"),
                credit.clone(),
                "0".to_owned(),
                credit,
                expected("us.tax_for_care_credit"),
                expected("us.care_credit"),
            ]
        );
        // The first child is on the first row, whoever was paid. The costs are in the row's last field.
        let row = |number: usize| {
            let last = first - 13 + 4 * number;
            page_1(&[format!("Table_Line2[0].Row{number}[0].f1_{last}")]).remove(0)
        };
        let costs: Vec<_> = case["expect"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|line| line["fact"] == "us.dependent.care_costs_shown")
            .map(|line| {
                line["value"]
                    .as_str()
                    .unwrap()
                    .trim_end_matches(".00")
                    .to_owned()
            })
            .collect();
        assert_eq!([row(1), row(2), row(3)], [&costs[0], &costs[1], ""]);
        // The street is above the rest of the address, in one field or two.
        let address = "PartITable[0].BodyRow1[0].ColB[0].f1_4";
        let provider = &case["household"]["care_providers"]["items"][0];
        let (street, city) = (provider["street"].as_str(), provider["city"].as_str());
        let (street, city) = (street.unwrap(), city.unwrap());
        let shown = if year == 2024 {
            street.to_owned()
        } else {
            format!("{street}\n{city}")
        };
        assert_eq!(page_1(&[address.to_owned()]), [shown]);
        // "No" to a household employee, and no mark for "Yes".
        let row = "PartITable[0].BodyRow1[0].ColD[0].c1_4";
        let boxes = [format!("{row}[0]"), format!("{row}[1]")]
            .map(|field| format!("topmostSubform[0].Page1[0].{field}"));
        assert_eq!(
            texts(&saved, &path, &boxes.each_ref().map(String::as_str)),
            ["", "X 2"]
        );
    }
}

#[test]
fn form_it_216_lists_the_youngest_first() {
    let case = include_str!("../../../cases/us-ny-2023-couple-childcare-five-children.json");
    let mut saved = with_details(case);
    // They are entered from oldest to youngest.
    for list in [
        "/household/dependents/items",
        "/household/returns/0/dependents",
    ] {
        let list = saved.pointer_mut(list).unwrap();
        list.as_array_mut().unwrap().reverse();
    }
    let case: Reply = serde_json::from_str(case).unwrap();
    let path = "ny/2023/it216";
    let children = case["household"]["dependents"]["items"].as_array().unwrap();
    let mut born: Vec<_> = (children.iter())
        .map(|child| child["birth_date"].as_str().unwrap().to_owned())
        .collect();
    born.sort();
    born.reverse();
    let dates = [
        "3 Year of Birth16",
        "3 Year of Birth 216",
        "3 Year of Birth316",
        "3 Year of Birth 416",
        "3 Year of Birth 516",
    ];
    let shown = texts(&saved, path, &dates);
    let wanted: Vec<_> = (born.iter())
        .map(|date| format!("{}{}{}", &date[5..7], &date[8..], &date[..4]))
        .collect();
    assert_eq!(shown, wanted);

    let provider = &case["household"]["care_providers"]["items"][0];
    let (city, rest) = provider["city"].as_str().unwrap().split_once(", ").unwrap();
    let (state, zip) = rest.split_once(' ').unwrap();
    let address = texts(&saved, path, &["2_1_b_city", "2_1_state", "2_1_ZIP"]);
    assert_eq!(address, [city, state, zip]);
    // Not a separate return, and every child is a dependent.
    let boxes = texts(&saved, path, &["Already Filed", "line 4", "line 10"]);
    assert_eq!(boxes, ["X No", "X Yes", ".20"]);
}

#[test]
fn form_it_216_says_what_does_not_fit() {
    let case = include_str!("../../../cases/us-ny-2024-couple-childcare-income-at-60000.json");
    let mut saved = with_details(case);
    assert_eq!(notes(&saved, "it216"), Vec::<String>::new());
    let street = "1234 An Invented Boulevard, Suite 5";
    let list = &mut saved["household"]["care_providers"]["items"];
    list[0]["street"] = street.into();
    assert_eq!(texts(&saved, "ny/2024/it216", &["2_1_b_street"]), [""]);
    assert!(notes(&saved, "it216").join(" ").contains(street));
    // The form has room for two, and one child is far from the most.
    let list = saved["household"]["care_providers"]["items"].as_array_mut();
    let list = list.unwrap();
    for id in ["c8", "c9"] {
        let mut more = list[0].clone();
        more["id"] = id.into();
        more["street"] = "1 Example Street".into();
        list.push(more);
    }
    let notes = notes(&saved, "it216").join(" ");
    assert!(notes.contains("everyone else you paid"));
    assert!(!notes.contains("every child after the fifth"));
}

#[test]
fn form_it_216_can_name_an_organization_that_pays_no_tax() {
    let case = include_str!("../../../cases/us-ny-2024-couple-childcare-income-at-60000.json");
    for (typed, printed) in [("Tax-Exempt", "TAXEXEMPT"), ("00-0000011", "000000011")] {
        let mut saved = with_details(case);
        saved["household"]["care_providers"]["items"][0]["number"] = typed.into();
        assert_eq!(texts(&saved, "ny/2024/it216", &["2_1_c"]), [printed]);
    }
}

/// What one form shows in these fields.
fn texts(saved: &Reply, path: &str, names: &[&str]) -> Vec<String> {
    let form = path.rsplit('/').next().unwrap();
    let pdf = pdf(&saved.to_string(), form, "return/r1", false, blank(path)).unwrap();
    let fields = fields(&pdf).unwrap();
    let shown = names.iter().map(|name| match &fields[*name].value {
        None | Some(Put::Drawn { .. }) => String::new(),
        Some(Put::Text(text) | Put::Spaced { text, .. }) => text.clone(),
        Some(Put::Check(mark)) => format!("X {mark}"),
    });
    shown.collect()
}

/// An employer's benefits are on the second page, and lower what counts on the first.
#[test]
fn form_2441_shows_benefits_from_an_employer() {
    let page_2 = |saved: &Reply, year: u16| {
        let names: Vec<_> = (1..=20)
            .map(|n| match n {
                5 => "topmostSubform[0].Page2[0].Line16_ReadOrder[0].f2_5[0]".to_owned(),
                n => format!("topmostSubform[0].Page2[0].f2_{n}[0]"),
            })
            .chain([0, 1].map(|n| format!("topmostSubform[0].Page2[0].c2_1[{n}]")))
            .collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        texts(saved, &format!("us/{year}/f2441"), &names).join(" ")
    };
    let line_3 = |saved: &Reply, year: u16, field: u16| {
        let name = format!("topmostSubform[0].Page1[0].f1_{field}[0]");
        texts(saved, &format!("us/{year}/f2441"), &[&name]).remove(0)
    };
    // Lines 12 to 31, and then the boxes on line 22. Lines 13 and 14 are blank.
    let both = with_details(include_str!(
        "../../../cases/us-2025-couple-childcare-benefits-two-children.json"
    ));
    assert_eq!(
        page_2(&both, 2025),
        "5000   5000 8640 5000 71480 45211 5000 5000 0 5000 0 5000 0 6000 5000 1000 3640 1000 X 1 "
    );
    assert_eq!(line_3(&both, 2025, 27), "1000");

    // Without a credit, the page ends at line 26, and the lines for the credit are blank.
    let none = with_details(include_str!(
        "../../../cases/us-2023-couple-childcare-benefits-no-credit.json"
    ));
    assert_eq!(
        page_2(&none, 2023),
        "5000   5000 6150 5000 58320 39741 5000 5000 0 5000 0 5000 0      X 1 "
    );
    assert_eq!(line_3(&none, 2023, 30), "");

    let plain = with_details(include_str!(
        "../../../cases/us-2025-couple-childcare-two-children.json"
    ));
    assert_eq!(page_2(&plain, 2025).trim(), "");
}

#[test]
fn form_it216_shows_what_counts_after_benefits() {
    let case =
        include_str!("../../../cases/us-ny-2025-couple-childcare-benefits-three-children.json");
    let plain = include_str!("../../../cases/us-ny-2024-couple-childcare-income-at-60000.json");
    let names = ["3a dollars16", "3b dollars16", "5 dollars16"];
    let shown = texts(&with_details(case), "ny/2025/it216", &names);
    assert_eq!(shown, ["3900", "3300", "3300"]);
    assert_eq!(texts(&with_details(plain), "ny/2024/it216", &names)[1], "");
}

/// The spouse's column is blank for someone who files alone, and zero for a spouse who can't have it.
#[test]
fn form_8880_has_a_column_for_each_spouse() {
    let page = |case: &str, year: u16| {
        let names: Vec<_> = (3..=20)
            .map(|n| match (n - 1) / 2 {
                row @ 1..=6 => {
                    format!("topmostSubform[0].Page1[0].Table_Ln1-6[0].BodyRow{row}[0].f1_{n}[0]")
                }
                _ => format!("topmostSubform[0].Page1[0].f1_{n}[0]"),
            })
            .collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        texts(&with_details(case), &format!("us/{year}/f8880"), &names).join(" ")
    };
    let couple = include_str!("../../../cases/us-2025-couple-savers-credit-one-student.json");
    assert_eq!(
        page(couple, 2025),
        "0 0 2410 0 2410 0 0 0 2410 0 2000 0 2000 51000 2 400 1953 400"
    );
    let couple = include_str!("../../../cases/us-2023-couple-savers-credit-after-withdrawals.json");
    assert_eq!(
        page(couple, 2023),
        "0 0 3181 1150 3181 1150 1321 1321 1860 0 1860 0 1860 62691 1 186 3757 186"
    );
    let single =
        include_str!("../../../cases/us-ny-2024-city-savers-credit-with-ira-deduction.json");
    assert_eq!(
        page(single, 2024),
        "3151  0  3151  0  3151  2000  2000 24604 2 400 1003 400"
    );
}

/// Schedule D, and a loss as each government wants it written.
#[test]
fn a_loss_is_shown_on_every_form() {
    let shown = |case: &str, form: &str, fields: &[&str]| {
        let fields: Vec<_> = (fields.iter())
            .map(|field| format!("topmostSubform[0].{field}"))
            .collect();
        let fields: Vec<_> = fields.iter().map(String::as_str).collect();
        texts(&with_details(case), form, &fields)
    };
    let loss = include_str!("../../../cases/us-2024-single-stock-loss-over-3000-dividends.json");
    let fields = [
        "Page1[0].c1_1[0]",
        "Page1[0].c1_1[1]",
        "Page1[0].f1_22[0]",
        "Page1[0].f1_43[0]",
        "Page2[0].f2_01[0]",
        "Page2[0].c2_1[0]",
        "Page2[0].c2_1[1]",
        "Page2[0].c2_2[0]",
        "Page2[0].TagCorrectingSubform[0].f2_04[0]",
        "Page2[0].c2_3[0]",
        "Page2[0].c2_3[1]",
    ];
    // The last amount goes between parentheses that are printed on the form.
    assert_eq!(
        shown(loss, "us/2024/f1040sd", &fields),
        [
            "", "X 2", "(8576)", "2397", "(6179)", "", "", "", "3000", "X 1", ""
        ]
    );
    let line_7 = "Page1[0].Line4a-11_ReadOrder[0].f1_52[0]";
    assert_eq!(shown(loss, "us/2024/f1040", &[line_7]), ["(3000)"]);

    let gain = include_str!("../../../cases/us-ny-2025-couple-city-stock-loss-carryovers.json");
    let fields = [
        "Page1[0].f1_22[0]",
        "Page1[0].f1_43[0]",
        "Page2[0].f2_1[0]",
        "Page2[0].c2_1[0]",
        "Page2[0].c2_2[0]",
        "Page2[0].f2_4[0]",
        "Page2[0].c2_3[0]",
        "Page2[0].c2_3[1]",
    ];
    assert_eq!(
        shown(gain, "us/2025/f1040sd", &fields),
        ["6740", "7284", "14024", "X 1", "X 1", "", "", ""]
    );
    let mut lost = with_details(gain);
    for broker in lost["household"]["broker_forms"]["items"]
        .as_array_mut()
        .unwrap()
    {
        for amount in ["short_proceeds", "long_proceeds"] {
            broker[amount] = "0.00".into();
        }
    }
    assert_eq!(texts(&lost, "ny/2025/it201", &["Line7"]), ["-3000"]);

    // With hardly any pay, the loss leaves less than no income, and every form still gets filled in.
    for pay in lost["household"]["w2s"]["items"].as_array_mut().unwrap() {
        for amount in ["wages", "social_security_wages", "medicare_wages"] {
            pay[amount] = "100.00".into();
        }
        for state in pay["states"]["items"].as_array_mut().unwrap() {
            state["wages"] = "100.00".into();
        }
    }
    for kind in ["interest_forms", "dividend_forms"] {
        lost["household"][kind]["items"] = serde_json::json!([]);
    }
    lost["household"]["returns"][0]["contact.main_home_in_us"] = true.into();
    lost["household"]["returns"][0]["lost_earned_income_credit"] = false.into();
    let reply: Reply = serde_json::from_str(&forms(&lost.to_string()).unwrap()).unwrap();
    // Massachusetts stops for any sale, so its forms never get this far.
    let forms = reply["forms"].as_array().unwrap().iter();
    for form in forms.filter(|form| form["agency"] != "ma") {
        assert_eq!(form["problems"], serde_json::json!([]), "{form}");
    }
    let asked = status(&lost.to_string(), "f1040");
    assert_eq!(
        asked["blocked"]["missing"],
        serde_json::json!([]),
        "{asked}"
    );
    let line_11 = "topmostSubform[0].Page1[0].f1_75[0]";
    let shown = texts(&lost, "us/2025/f1040", &[line_11]).remove(0);
    assert!(shown.starts_with('('), "{shown}");
}

/// The boxes for an account abroad, on the federal form and the state's.
#[test]
fn an_account_abroad_is_declared() {
    for (year, case) in [
        (
            2023,
            include_str!("../../../cases/us-ny-2023-city-savings-penalties.json"),
        ),
        (2025, TWO_JOBS_2025),
    ] {
        let mut saved = with_details(case);
        let part = if year == 2025 {
            "TagcorrectingSubform[0]."
        } else {
            ""
        };
        let page = "topmostSubform[0].Page1[0].";
        let fields = [
            format!("{page}{part}c1_1[0]"),
            format!("{page}{part}c1_1[1]"),
            format!("{page}c1_2[0]"),
            format!("{page}c1_2[1]"),
            format!("{page}f1_65[0]"),
            format!("{page}c1_3[0]"),
            format!("{page}c1_3[1]"),
        ];
        let part_3 = |saved: &Reply| {
            let names = fields.each_ref().map(String::as_str);
            texts(saved, &format!("us/{year}/f1040sb"), &names)
        };
        let state = |saved: &Reply| {
            texts(saved, &format!("ny/{year}/it201"), &["Foreign_account"]).remove(0)
        };
        assert_eq!(state(&saved), "X no");
        let answers = &mut saved["household"]["returns"][0];
        answers["had_foreign_account"] = true.into();
        answers["has_large_foreign_assets"] = false.into();
        answers["must_report_foreign_accounts"] = false.into();
        assert_eq!(part_3(&saved), ["X 1", "", "", "X 2", "", "", "X 2"]);
        assert_eq!(state(&saved), "X yes");
        // The countries are only for accounts that must be reported.
        saved["household"]["returns"][0]["must_report_foreign_accounts"] = true.into();
        let asked = status(&saved.to_string(), "f1040sb");
        assert!(
            asked["details"]
                .as_array()
                .unwrap()
                .iter()
                .any(|detail| detail["fact"] == "facts.foreign_account_countries"),
            "{asked}"
        );
        saved["household"]["returns"][0]["foreign_account_countries"] = "Canada, Norway".into();
        assert_eq!(
            part_3(&saved),
            ["X 1", "", "X 1", "", "Canada, Norway", "", "X 2"]
        );
    }
}

/// Page 1 has the totals, and page 2 is again for each student.
#[test]
fn form_8863_has_a_page_for_each_student() {
    let page = |saved: &Reply, year: u16, page: &str| {
        let path = format!("us/{year}/f8863");
        let pdf = pdf(
            &saved.to_string(),
            "f8863",
            "return/r1",
            false,
            blank(&path),
        )
        .unwrap();
        let mut all = shown(&pdf, page);
        all.retain(|(_, value)| !value.is_empty());
        all.sort();
        let all = all.iter().map(|(name, value)| {
            let name = name.rsplit('.').next().unwrap().trim_end_matches("[0]");
            format!("{name}={}", value.replace('\n', "/"))
        });
        all.collect::<Vec<_>>().join(" ")
    };
    let (first, second) = (
        "topmostSubform[0].Page1[0].f1_",
        "topmostSubform[0].Page2[0].",
    );
    let one = include_str!("../../../cases/us-2025-couple-daughter-in-college-full-credit.json");
    let mut one = with_details(one);
    assert_eq!(
        page(&one, 2025, first),
        "10=1 11=000 12=2500 13=1000 14=1500 15=0 1=Maria Q Example & Sam Example-Sample 24=0 25=1500 5=2500 6=180000 7=121531 8=58469 9=20000"
    );
    assert_eq!(
        page(&one, 2025, second),
        "c2_1=X Yes c2_2[1]=X No f2_10=100 Example Avenue/Albany, NY 12207 f2_11=0 f2_12=0 f2_13=0 f2_14=0 f2_15=0 f2_16=0 f2_17=0 f2_18=2 f2_19=1 f2_9=Invented State College f2_2=900 f2_3=00 f2_4=0001 f2_6=000 f2_7=00 f2_8=0003 c2_5[1]=X No c2_6=X Yes c2_7[1]=X No c2_8[1]=X No f2-5=Wren Sampleton f2_1=Maria Q Example & Sam Example-Sample f2_31=4000 f2_32=2000 f2_33=500 f2_34=2500"
    );
    // Box 7 of last year's 1098-T.
    let boxes = "topmostSubform[0].Page2[0].Line22a[0].c2_";
    assert_eq!(page(&one, 2025, boxes), "1=X Yes 2[1]=X No");
    one["household"]["students"]["items"][0]["paid_ahead_last_year"] = true.into();
    assert_eq!(page(&one, 2025, boxes), "1=X Yes 2=X Yes");
    let two = include_str!("../../../cases/us-2023-couple-two-students-one-for-each-credit.json");
    let two = with_details(two);
    assert_eq!(
        page(&two, 2023, first),
        "10=0 11=629 12=1573 13=629 14=944 15=6421 16=6421 17=1284 18=180000 19=167430 1=Maria Q Example & Sam Example-Sample 20=12570 21=20000 22=0 23=629 24=808 25=1752 5=2500 6=180000 7=167430 8=12570 9=20000"
    );
    assert_eq!(
        page(&two, 2023, second),
        "c2_1=X Yes c2_2[1]=X No f2_10=0 f2_11=0 f2_12=0 f2_13=0 f2_14=0 f2_15=0 f2_16=2 f2_17=1 f2_7=Made-Up University f2_8=25 Sample Street/Syracuse, NY 13202 f2_9=0 NameShown=Maria Q Example & Sam Example-Sample f2_1=900 f2_2=00 f2_3=0001 StudentName=Robin Pretendson f2_4=000 f2_5=00 f2_6=0003 c2_5[1]=X No c2_6=X Yes c2_7[1]=X No c2_8[1]=X No f2_29=4000 f2_30=2000 f2_31=500 f2_32=2500"
    );
    assert_eq!(
        page(&two, 2023, &format!("Copy 2.{second}")),
        "c2_1=X Yes c2_2[1]=X No f2_10=0 f2_11=0 f2_12=0 f2_13=0 f2_14=0 f2_15=0 f2_16=2 f2_17=2 f2_7=Imaginary Graduate School f2_8=8 Example Plaza/Ithaca, NY 14850 f2_9=0 NameShown=Maria Q Example & Sam Example-Sample f2_1=900 f2_2=00 f2_3=0001 StudentName=Casey Pretendson f2_4=000 f2_5=00 f2_6=0002 c2_5[1]=X No c2_6=X Yes c2_7=X Yes f2_33=6421"
    );
    // Someone under 24 checks the box at line 7 instead of filling in line 8.
    let young =
        include_str!("../../../cases/us-2025-single-21-loses-refundable-college-credit.json");
    let mut young = with_details(young);
    let status_of = |saved: &Reply| status(&saved.to_string(), "f8863");
    assert_eq!(status_of(&young)["ready"], false);
    // Without the school's number, there is no such credit.
    let student = &mut young["household"]["students"]["items"][0];
    student["name"] = "Maria Q Example".into();
    student["number"] = "900-00-0001".into();
    student["school_number"] = "00-0000021".into();
    assert_eq!(status_of(&young)["ready"], true);
    assert_eq!(
        page(&young, 2025, "topmostSubform[0].Page1[0].c1_"),
        "1=X 1"
    );
    let line_8 = "topmostSubform[0].Page1[0].f1_13[0]";
    assert_eq!(texts(&young, "us/2025/f8863", &[line_8]), [""]);
}

/// The names of the answers that a form leaves a blank for.
fn blanks(saved: &Reply, form: &str) -> Vec<String> {
    let status = status(&saved.to_string(), form);
    let blank = status["blank"].as_array().unwrap().iter();
    blank
        .map(|about| about["fact"].as_str().unwrap().to_owned())
        .collect()
}

fn notes(saved: &Reply, form: &str) -> Vec<String> {
    let status = status(&saved.to_string(), form);
    let notes = status["by_hand"].as_array().unwrap().iter();
    notes
        .map(|note| {
            format!(
                "{}: {}",
                note["label"].as_str().unwrap(),
                note["what"].as_str().unwrap()
            )
        })
        .collect()
}

#[test]
fn names_and_numbers_go_on_every_form() {
    let couple = include_str!("../../../cases/us-ny-2025-couple-city-three-w2s.json");
    let saved = with_details(couple);
    let page_1 = |name: &str| format!("topmostSubform[0].Page1[0].{name}[0]");
    let names = ["f1_14", "f1_15", "f1_16", "f1_17", "f1_18", "f1_19"].map(page_1);
    let names = names.each_ref().map(String::as_str);
    assert_eq!(
        texts(&saved, "us/2025/f1040", &names),
        [
            "Maria Q",
            "Example",
            "900000001",
            "Sam",
            "Example-Sample",
            "900000002"
        ]
    );
    // Only this return's federal side has a refund, so only there is the account needed.
    let bank = [
        "topmostSubform[0].Page2[0].RoutingNo[0].f2_32[0]",
        "topmostSubform[0].Page2[0].c2_16[1]",
        "topmostSubform[0].Page2[0].AccountNo[0].f2_33[0]",
    ];
    assert_eq!(
        texts(&saved, "us/2025/f1040", &bank),
        ["011111111", "X 2", "12-3456"]
    );
    let state = [
        "Name_as_page1",
        "TP_SSN",
        "Spouse_SSN",
        "TP_MI",
        "Spouse_MI",
        "SD_code",
        "day_ac",
        "day_phone",
        "Line83b_routing",
        "Line78_refund",
    ];
    assert_eq!(
        texts(&saved, "ny/2025/it201", &state),
        [
            "Maria Q Example & Sam Example-Sample",
            "900000001",
            "900000002",
            "Q",
            "",
            "068",
            "212",
            "555-0100",
            "",
            "",
        ]
    );
    // Each W-2 has the number of the person it belongs to.
    let boxes = ["Box_a", "2_Box_a"];
    let shown = texts(&saved, "ny/2025/it2", &boxes);
    assert!(
        shown.iter().all(|number| number.starts_with("90000000")),
        "{shown:?}"
    );

    // Only the signature is left to do by hand.
    let left = notes(&saved, "f1040").join(" ");
    assert_eq!(left, "Sign Here: Signature and date, for each of you");
    assert!(notes(&saved, "it2").is_empty());
}

#[test]
fn a_new_york_refund_shows_the_account() {
    let retired = include_str!("../../../cases/us-ny-2024-retired-four-withheld-1099rs.json");
    let saved = with_details(retired);
    let fields = [
        "Line78_refund",
        "Line83a_account",
        "Line83b_routing",
        "Line83c_account_num",
    ];
    assert_eq!(
        texts(&saved, "ny/2024/it201", &fields),
        [
            "X direct deposit",
            "X personal savings",
            "011111111",
            "12-3456"
        ]
    );
    // The names are on the second copy too, and each record has its owner's number.
    let fields = [
        "Recipent's Name",
        "Recipient's SSN",
        "Recipient's ID",
        "Recipient's ID3",
    ];
    let shown = texts(&saved, "ny/2024/it1099r", &fields);
    assert_eq!(
        shown,
        ["Maria Q Example", "900000001", "900000001", "900000001"]
    );
    let second = [
        "Copy 2.Recipent's Name",
        "Copy 2.Recipient's SSN",
        "Copy 2.Recipient's ID",
    ];
    let shown = texts(&saved, "ny/2024/it1099r", &second);
    assert_eq!(shown, ["Maria Q Example", "900000001", "900000001"]);
}

/// Every box that used to be left for a pen shows an answer.
#[test]
fn answers_go_where_a_pen_was_needed() {
    let retired = include_str!("../../../cases/us-ny-2024-retired-four-withheld-1099rs.json");
    let mut saved = with_details(retired);
    let person = &mut saved["household"]["people"][0];
    person["identity.protection_pin"] = "123456".into();
    person["identity.gives_to_campaign_fund"] = true.into();
    person["new_york_person.city_residence"] = "No".into();
    person["new_york_person.has_city_living_quarters"] = true.into();
    person["new_york_person.days_in_city"] = 40.into();
    let answers = &mut saved["household"]["returns"][0];
    answers["refund.account_kind"] = "paper_check".into();
    answers["designee.allowed"] = false.into();
    let blank = blanks(&saved, "it201");
    assert_eq!(blank, ["facts.new_york.lived_elsewhere"]);
    let page = |number: usize, name: &str| format!("topmostSubform[0].Page{number}[0].{name}");
    let federal = [
        page(1, "c1_1[0]"),
        page(1, "c1_2[0]"),
        page(2, "c2_6[1]"),
        page(2, "f2_30[0]"),
        page(2, "f2_34[0]"),
        page(2, "RoutingNo[0].f2_25[0]"),
    ];
    let federal = federal.each_ref().map(String::as_str);
    assert_eq!(
        texts(&saved, "us/2024/f1040", &federal),
        ["X 1", "", "X 2", "", "123456", ""]
    );
    let state = [
        "TP_mail_country",
        "TP_home_address",
        "E1",
        "E2",
        "F1_NYC",
        "Line78_refund",
        "Line83b_routing",
        "3rd_party_box",
    ];
    assert_eq!(
        texts(&saved, "ny/2024/it201", &state),
        [
            "United States",
            "",
            "X yes",
            "40",
            "",
            "X check",
            "",
            "X no"
        ]
    );

    // What only matters after a yes is asked about after it.
    let answers = &mut saved["household"]["returns"][0];
    answers["designee.allowed"] = true.into();
    answers["new_york.lived_elsewhere"] = true.into();
    assert_eq!(
        blanks(&saved, "it201"),
        [
            "facts.new_york.home_street",
            "facts.new_york.home_city",
            "facts.new_york.home_zip_code",
            "facts.designee.name",
            "facts.designee.phone",
            "facts.designee.email",
            "facts.designee.pin",
        ]
    );
}

/// "If the total distribution was rolled over, enter -0- on line 4b", and the same for line 5b.
#[test]
fn what_was_all_rolled_over_is_a_zero() {
    let case = include_str!("../../../cases/us-ny-2024-city-two-jobs.json");
    let mut saved: Reply = serde_json::from_str(&saved(case)).unwrap();
    let rolled = include_str!("../../../cases/us-ny-2023-city-rollover-and-early-pension.json");
    let rolled: Reply = serde_json::from_str(rolled).unwrap();
    let forms = rolled["household"]["retirement_forms"]["items"].as_array();
    let form = (forms.unwrap().iter()).find(|form| form["code"] == "DirectRolloverG");
    let mut form = form.unwrap().clone();
    form["owner"] = saved["household"]["people"][0]["id"].clone();
    form["ira"] = false.into();
    let name = |field: &str| format!("topmostSubform[0].Page1[0].Line4a-11_ReadOrder[0].{field}");
    let fields = ["f1_47[0]", "f1_49[0]"].map(name);
    let fields = fields.each_ref().map(String::as_str);
    assert_eq!(texts(&saved, "us/2024/f1040", &fields), ["", ""]);
    saved["household"]["retirement_forms"] =
        serde_json::json!({ "complete": true, "items": [form] });
    assert_eq!(texts(&saved, "us/2024/f1040", &fields), ["", "0"]);
}

/// The instructions for line 44 ask for it on a sheet of its own.
#[test]
fn union_dues_added_back_get_their_own_page() {
    let pages = |dues: bool| {
        let line = r#"{"label": "K", "fact": "us.agi", "field": {"page": 4, "x": 72, "y": 640}, "format": "text", "says": "K", "blank_unless": "us.agi"}"#;
        let placed = place(if dues { line } else { "" }, "");
        let form = blank("ny/2025/it196");
        let copies = placed.copies;
        let made = crate::forms::fill_pdf(form, &copies, None).unwrap();
        crate::forms::pages(&made).unwrap()
    };
    assert_eq!((pages(false), pages(true)), (3, 4));
}

/// A second line drawn on a page mustn't take the font away from the first.
#[test]
fn two_lines_can_be_drawn_on_one_page() {
    let drawn = |y, text: &str| {
        let text = text.to_owned();
        (
            String::new(),
            Put::Drawn {
                page: 1,
                x: 72,
                y,
                text,
            },
        )
    };
    let values = vec![drawn(700, "One"), drawn(680, "Two")];
    let form = blank("us/2024/f1040");
    let made = crate::forms::fill_pdf(form, &[values], None).unwrap();
    let document = lopdf::Document::load_mem(&made).unwrap();
    let page = document.page_iter().next().unwrap();
    let fonts = document.get_page_fonts(page).unwrap();
    assert!(fonts.contains_key(&b"HenryTaxText"[..]));
}

/// Without a detail its box is blank and the user is told. It never stops a return.
#[test]
fn a_missing_detail_is_asked_for() {
    let case = include_str!("../../../cases/us-ny-2023-city-two-jobs.json");
    let mut saved = with_details(case);
    let person = saved["household"]["people"][0].as_object_mut().unwrap();
    person.remove("identity.last_name");
    let names = [
        "topmostSubform[0].Page1[0].f1_04[0]",
        "topmostSubform[0].Page1[0].f1_05[0]",
    ];
    assert_eq!(texts(&saved, "us/2023/f1040", &names), ["Maria Q", ""]);
    assert_eq!(texts(&saved, "ny/2023/it201", &["Name_as_page1"]), [""]);
    assert!(blanks(&saved, "f1040").contains(&"facts.identity.last_name".to_owned()));

    // One that can't be right is reported, without repeating it.
    let person = &mut saved["household"]["people"][0];
    person["identity.social_security_number"] = "900-00-001".into();
    let status = status(&saved.to_string(), "f1040");
    assert_eq!(status["ready"], false);
    let problems = status["problems"].to_string();
    assert!(
        problems.contains("needs 9 digits") && !problems.contains("900"),
        "{problems}"
    );

    // One that is too long for its box is left to write in.
    let person = &mut saved["household"]["people"][0];
    person["identity.social_security_number"] = "900-00-0001".into();
    person["identity.first_name"] = "Maximiliana Josephine".into();
    let left = notes(&saved, "it201").join(" ");
    assert!(
        left.contains("`Maximiliana Josephine`, because it is too long"),
        "{left}"
    );
}

/// A child whom the other parent claims isn't among the dependents, but other places show them.
#[test]
fn a_child_whom_the_other_parent_claims_is_shown_elsewhere() {
    let named = |case: &str| {
        let mut saved = with_details(case);
        let children = saved["household"]["dependents"]["items"].as_array_mut();
        for (child, name) in children.unwrap().iter_mut().zip(["Robin", "Casey"]) {
            child["first_name"] = name.into();
            child["last_name"] = "Sample".into();
        }
        saved
    };
    let only = include_str!(
        "../../../cases/us-ma-2024-head-of-household-daughter-claimed-by-other-parent.json"
    );
    let names = [
        "topmostSubform[0].Page1[0].f1_18[0]",
        "topmostSubform[0].Page1[0].Table_Dependents[0].Row1[0].f1_20[0]",
    ];
    let saved = named(only);
    assert_eq!(texts(&saved, "us/2024/f1040", &names), ["Robin Sample", ""]);
    assert_eq!(
        texts(&saved, "ma/2024/schdi", &["First Name #1"]),
        ["Robin"]
    );
    let box_on = |saved: &Reply, path: &str, field: &str| {
        let form = path.rsplit('/').next().unwrap();
        let made = pdf(&saved.to_string(), form, "return/r1", false, blank(path)).unwrap();
        fields(&made).unwrap()[field].value.clone()
    };
    let oval = "custodial parent has released claim to exemption for children";
    let yes = Some(Put::Check("Yes".into()));
    assert_eq!(box_on(&saved, "ma/2024/form1", oval), yes);

    // A dependent makes this one a head of household, so the other child's name isn't needed.
    let two = include_str!(
        "../../../cases/us-ny-2023-head-of-household-one-child-claimed-by-other-parent.json"
    );
    let saved = named(two);
    let row = |n: usize| match n {
        1 => "topmostSubform[0].Page1[0].Table_Dependents[0].Row1[0].f1_19[0]",
        _ => "topmostSubform[0].Page1[0].Table_Dependents[0].Row2[0].f1_22[0]",
    };
    let found = texts(&saved, "us/2023/f1040", &[names[0], row(1), row(2)]);
    assert_eq!(found[0], "");
    assert!(!found[1].is_empty() && found[2].is_empty(), "{found:?}");

    // Form IT-216 asks whether everyone in care is a dependent.
    let care = include_str!(
        "../../../cases/us-ny-2025-head-of-household-childcare-son-claimed-by-other-parent.json"
    );
    let no = Some(Put::Check("No".into()));
    let saved = named(care);
    assert_eq!(box_on(&saved, "ny/2025/it216", "line 4"), no);
    let name = ["topmostSubform[0].Page1[0].f1_29[0]"];
    assert_eq!(texts(&saved, "us/2025/f1040", &name), ["Robin Sample"]);
    let earlier =
        include_str!("../../../cases/us-ma-2023-found-son-of-10-claimed-by-other-parent.json");
    let found = texts(&named(earlier), "us/2023/f1040", &names[..1]);
    assert_eq!(found, ["Robin Sample"]);
}

#[test]
fn a_child_has_a_full_name() {
    let case = include_str!("../../../cases/us-2023-couple-three-children.json");
    let mut file: Reply = serde_json::from_str(&saved(case)).unwrap();
    let child = &mut file["household"]["dependents"]["items"][0];
    child["first_name"] = "Robin".into();
    let name = "topmostSubform[0].Page1[0].Table_Dependents[0].Row1[0].f1_19[0]";
    let path = "us/2023/f1040";
    let has = |file: &Reply| {
        let missing = format!("{}", status(&file.to_string(), "f1040")["details"]);
        let made = pdf(&file.to_string(), "f1040", "return/r1", false, blank(path)).unwrap();
        (missing, fields(&made).unwrap()[name].value.clone())
    };
    assert!(has(&file).0.contains("facts.dependent.last_name"));
    file["household"]["dependents"]["items"][0]["last_name"] = "Sample".into();
    assert_eq!(has(&file).1, Some(Put::Text("Robin Sample".into())));
}

#[test]
fn schedule_eic_lists_three_children() {
    let case = include_str!("../../../cases/us-2025-couple-seven-children-refund.json");
    let mut file: Reply = serde_json::from_str(&saved(case)).unwrap();
    let home = &mut file["household"];
    let work = home["w2s"]["items"].as_array_mut().unwrap();
    work.truncate(1);
    work[0]["wages"] = "30000".into();
    home["returns"][0]["lost_earned_income_credit"] = false.into();
    home["returns"][0]["has_unlisted_child"] = false.into();
    home["returns"][0]["contact.main_home_in_us"] = true.into();
    let children = home["dependents"]["items"].as_array_mut().unwrap();
    assert!(children.len() > 3);
    for child in children.iter_mut() {
        child["ssn_valid_for_work"] = true.into();
    }
    // The first doesn't count, so the next three are listed.
    children[0]["ssn_valid_for_work"] = false.into();
    children[1]["birth_date"] = "2010-05-05".into();
    children[2]["birth_date"] = "2003-05-05".into();
    children[2]["full_time_student"] = true.into();
    children[3]["birth_date"] = "1999-05-05".into();
    children[3]["disabled"] = true.into();
    let path = "us/2025/f1040sei";
    let made = pdf(
        &file.to_string(),
        "f1040sei",
        "return/r1",
        false,
        blank(path),
    )
    .unwrap();
    let found = fields(&made).unwrap();
    let value = |name: &str| {
        found[&format!("topmostSubform[0].Page1[0].{name}")]
            .value
            .clone()
    };
    let year = |fields: [&str; 4]| {
        fields.map(&value).map(|digit| match digit {
            Some(Put::Text(digit)) => digit,
            other => panic!("{other:?}"),
        })
    };
    let first = ["f1_09[0]", "f1_10[0]", "f1_11[0]", "f1_12[0]"];
    let names = first.map(|name| format!("Year1_ReadOrder[0].{name}"));
    assert_eq!(year(names.each_ref().map(String::as_str)).concat(), "2010");
    let third = ["f1_17[0]", "f1_18[0]", "f1_19[0]", "f1_20[0]"];
    assert_eq!(year(third).concat(), "1999");
    let (yes, no) = (Some(Put::Check("1".into())), Some(Put::Check("2".into())));
    // Under 19, a student, and neither.
    assert_eq!(
        value("Line4a_Child1_ReadOrder[0].Yes_ReadOrder[0].c1_1[0]"),
        None
    );
    assert_eq!(value("Line4a_Child1_ReadOrder[0].c1_1[0]"), None);
    assert_eq!(
        value("Line4a_Child2_ReadOrder[0].Yes_ReadOrder[0].c1_2[0]"),
        yes
    );
    assert_eq!(value("c1_3[0]"), no);
    assert_eq!(value("Line4b_Child3_Yes_ReadOrder[0].c1_6[0]"), yes);
    assert_eq!(value("f1_26[0]"), Some(Put::Text("12".into())));
}

// Line 36 has the number of dependents until 2024, and dollars after that.
#[test]
fn new_york_lists_the_children() {
    let of_2024 = include_str!("../../../cases/us-ny-2024-head-of-household-city-all-credits.json");
    let of_2025 =
        include_str!("../../../cases/us-ny-2025-head-of-household-city-seven-children.json");
    for (case, year, children, line_36) in [(of_2024, 2024, 2, "2"), (of_2025, 2025, 7, "7000")] {
        let mut file: Reply = serde_json::from_str(&saved(case)).unwrap();
        // Everyone is young enough for the child credit.
        for child in file["household"]["dependents"]["items"]
            .as_array_mut()
            .unwrap()
        {
            child["birth_date"] = "2012-02-03".into();
        }
        let child = &mut file["household"]["dependents"]["items"][0];
        child["first_name"] = "Robin".into();
        child["last_name"] = "Sample".into();
        let born = "02032012";

        let path = |form: &str| format!("ny/{year}/{form}");
        let last = format!("H_dependent_dob{children}");
        let after = format!("H_dependent_dob{}", children + 1);
        let shown = texts(
            &file,
            &path("it201"),
            &["H_first1", "H_last1", "H_dependent_dob1", "Line36"],
        );
        assert_eq!(shown, ["Robin", "Sample", born, line_36]);
        assert_ne!(texts(&file, &path("it201"), &[&last]), [""]);
        if children < 7 {
            assert_eq!(texts(&file, &path("it201"), &[&after]), [""]);
        }

        let boxes: &[&str] = if year == 2024 {
            &[
                "First Name 1",
                "Last Name 1",
                "Year of Birth 1",
                "Line 1",
                "Line 2",
            ]
        } else {
            &["Page 1 Zone 51", "Page 1 Zone 63", "Page 1 Zone 81"]
        };
        let shown = texts(&file, &path("it213"), boxes);
        assert_eq!(shown[..3], ["Robin", "Sample", born]);
        assert!(shown[3..].iter().all(|mark| mark == "X Yes"));
        let more = notes(&file, "it213").join(" ").contains("IT-213-ATT");
        assert_eq!(more, children > 6);

        let shown = texts(
            &file,
            &path("it215"),
            &["ln34fn1", "ln34birth1", "month1", "Line 3"],
        );
        assert_eq!(shown, ["Robin", born, "12", "X Yes"]);

        // A name that is too long is left to write in.
        file["household"]["dependents"]["items"][0]["first_name"] = "Maximiliana Josephine".into();
        assert_eq!(texts(&file, &path("it215"), &["ln34fn1"]), [""]);
        let left = notes(&file, "it215").join(" ");
        assert!(left.contains("`Maximiliana Josephine`"), "{left}");
    }
}

#[test]
fn massachusetts_lists_tax_withheld_from_interest_and_dividends() {
    let case = include_str!("../../../cases/us-ma-2025-limited-income-credit-couple.json");
    let mut file: Reply = serde_json::from_str(&saved(case)).unwrap();
    let title = "Add some 1099-INTs";
    let steps = |file: &Reply| filing(&file.to_string(), "ma")["steps"].to_string();
    assert!(!steps(&file).contains(title));
    let mut withhold = |list: &str, payer: &str, amount: &str| {
        let form = &mut file["household"][list]["items"][0];
        form["payer"] = payer.into();
        form["payer_id"] = "00-0000081".into();
        form["state_withheld"] = amount.into();
        form["withheld_state"] = "MA".into();
    };
    withhold("interest_forms", "Invented Bank", "12.40");
    withhold("dividend_forms", "Invented Fund", "7.20");
    let path = "ma/2025/sch62wh";
    let row = |number: usize| {
        let names = [
            "a Payer name",
            "b Payer ID number",
            "c Massachusetts personal income tax withheld",
        ]
        .map(|name| format!("Part 1, line {number}{name}"));
        texts(&file, path, &names.each_ref().map(String::as_str))
    };
    // The pension comes first.
    assert_eq!(row(2), ["Invented Bank", "000000081", "12"]);
    assert_eq!(row(3), ["Invented Fund", "000000081", "7"]);
    assert_eq!(row(4), ["", "", ""]);
    assert!(steps(&file).contains(title) && steps(&file).contains("Add some 1099-DIVs"));
}

#[test]
fn schedule_1a_shows_tips_overtime_and_car_loans() {
    let mut file: Reply = serde_json::from_str(&saved(TWO_JOBS_2025)).unwrap();
    let path = "us/2025/f1040s1a";
    let answers = &mut file["household"]["returns"][0];
    for gate in ["had_tips", "had_overtime", "paid_car_loan_interest"] {
        answers[gate] = true.into();
    }
    for (job, (tips, overtime)) in [("1000.40", "0"), ("0.40", "300")].into_iter().enumerate() {
        let job = &mut file["household"]["w2s"]["items"][job];
        job["qualified_tips"] = tips.into();
        job["qualified_overtime"] = overtime.into();
    }
    let car = |id: &str, vin: &str, qualifies: bool, interest: &str| {
        serde_json::json!({
            "id": id, "owner": "p1", "vin": vin, "qualifies": qualifies, "interest": interest
        })
    };
    let first = car("c1", "00000000000000001", true, "400.40");
    let used = car("c2", "00000000000000002", false, "900");
    let second = car("c3", "00000000000000003", true, "50.40");
    file["household"]["car_loans"] =
        serde_json::json!({ "complete": true, "items": [first, used, second] });

    let page_1 = |file: &Reply, numbers: std::ops::RangeInclusive<u32>| {
        let names: Vec<_> = numbers
            .map(|number| format!("form1[0].Page1[0].f1_{number:02}[0]"))
            .collect();
        texts(
            file,
            path,
            &names.iter().map(String::as_str).collect::<Vec<_>>(),
        )
    };
    // Lines 4a to 7. There are two employers.
    assert_eq!(
        page_1(&file, 10..=15),
        ["0", "0", "1001", "", "1001", "1001"]
    );
    // Lines 9 to 13. Income is under the limit, so the form skips lines 11 and 12.
    assert_eq!(page_1(&file, 17..=21), ["150000", "0", "", "", "1001"]);
    assert_eq!(page_1(&file, 22..=25), ["300", "", "300", "300"]);
    assert_eq!(page_1(&file, 27..=31), ["150000", "0", "", "", "300"]);

    let table = "form1[0].Page2[0].Table_Line22[0].";
    let rows = [
        "Line22a[0].VIN-1_Comb[0].f2_01[0]",
        "Line22a[0].f2_02[0]",
        "Line22a[0].f2_03[0]",
        "Line22b[0].VIN-2_Comb[0].f2_04[0]",
        "Line22b[0].f2_05[0]",
        "Line22b[0].f2_06[0]",
    ]
    .map(|name| format!("{table}{name}"));
    let shown = texts(&file, path, &rows.each_ref().map(String::as_str));
    let (one, three) = ("00000000000000001", "00000000000000003");
    assert_eq!(shown, [one, "", "400", three, "", "50"]);
    let page_2 = ["07", "08", "14", "15", "19", "22", "23"]
        .map(|number| format!("form1[0].Page2[0].f2_{number}[0]"));
    let shown = texts(&file, path, &page_2.each_ref().map(String::as_str));
    // 400.40 + 50.40. The part for people who are 65 stays blank.
    assert_eq!(shown, ["451", "451", "451", "", "", "", "1752"]);
}

/// A saved return with a business, and the details that only its forms need.
fn with_business_details(case: &str) -> Reply {
    let mut saved = with_details(case);
    let businesses = saved["household"]["businesses"]["items"]
        .as_array_mut()
        .unwrap();
    for business in businesses {
        for (name, answer) in [
            ("work", "Invented design for small shops"),
            ("code", "541400"),
            ("name", "Invented Studio"),
            ("ein", "12-3456789"),
            ("street", "1 Made Up Street"),
            ("city", "Albany, NY 12207"),
            ("car_first_used", "2022-03-04"),
        ] {
            business[name] = answer.into();
        }
        for (name, answer) in [
            ("started_this_year", true),
            ("must_send_1099s", true),
            ("sends_1099s", false),
            ("car_used_privately", true),
            ("has_another_car", false),
            ("has_mileage_records", true),
            ("mileage_records_are_written", true),
        ] {
            business[name] = answer.into();
        }
        for cost in business["costs"]["items"].as_array_mut().unwrap() {
            if cost["kind"] == "SomethingElse" {
                cost["what"] = "Software".into();
            }
        }
    }
    saved
}

#[test]
fn a_business_fills_in_its_own_forms() {
    let couple = with_business_details(include_str!(
        "../../../cases/us-2025-couple-self-employed-two-businesses.json"
    ))
    .to_string();
    let shown = |form: &str, copy: usize, fields: &[&str]| {
        let path = format!("us/2025/{form}");
        let made = pdf(&couple, form, "return/r1", false, blank(&path)).unwrap();
        let prefix = "topmostSubform[0].";
        let all = shown(&made, prefix);
        let find = |field: &&str| {
            let found = all.iter().filter(|(name, _)| name == field).nth(copy);
            found.map(|(_, text)| text.clone()).unwrap_or_default()
        };
        fields.iter().map(find).collect::<Vec<_>>()
    };
    let fields = [
        "Page1[0].f1_1[0]",
        "Page1[0].BComb[0].f1_4[0]",
        "Page1[0].c1_1[0]",
        "Page1[0].c1_2[0]",
        "Page1[0].c1_5[1]",
        "Page1[0].f1_10[0]",
        "Page1[0].f1_46[0]",
        "Page2[0].f2_12[0]",
        "Page2[0].c2_6[1]",
    ];
    assert_eq!(
        shown("f1040sc", 0, &fields),
        [
            "Maria Example",
            "541400",
            "X 1",
            "X Yes",
            "X No",
            "66340",
            "58010",
            "3150",
            "X 2"
        ]
    );
    let row = |n: usize| {
        format!(
            "Page1[0].Table[0].Row1{}[0].f1_{:02}[0]",
            ["i", "ii"][n / 3],
            n + 3
        )
    };
    let rows: Vec<_> = (0..6).map(row).collect();
    let rows: Vec<_> = rows.iter().map(String::as_str).collect();
    assert_eq!(
        shown("f8995", 0, &rows),
        [
            "Maria Example",
            "900-00-0001",
            "53911",
            "Sam Example-Sample",
            "900-00-0002",
            "28607"
        ]
    );
}

/// Sam has both businesses. Form 8995 has a row for each, and Schedule SE is only filled in once.
#[test]
fn two_businesses_of_one_person_share_schedule_se() {
    let couple = with_business_details(include_str!(
        "../../../cases/us-ma-2025-couple-job-and-two-businesses.json"
    ))
    .to_string();
    let all = |form: &str, name: &str| -> Vec<String> {
        let path = format!("us/2025/{form}");
        let made = pdf(&couple, form, "return/r1", false, blank(&path)).unwrap();
        // A second copy has its own prefix.
        let name = format!("topmostSubform[0].Page1[0].{name}");
        let fields = shown(&made, "").into_iter();
        (fields.filter(|(field, _)| field.ends_with(&name)))
            .map(|(_, text)| text)
            .collect()
    };
    // In order of the field names, so "Copy 2" is first.
    assert_eq!(all("f1040sc", "f1_46[0]"), ["3207", "9979"]);
    assert_eq!(all("f1040sse", "f1_5[0]").len(), 1);
    let sam = "Sam Example-Sample";
    for (row, first, wanted) in [("i", 3, "9277"), ("ii", 6, "2977")] {
        let cell = |at: usize| format!("Table[0].Row1{row}[0].f1_{at:02}[0]");
        assert_eq!(all("f8995", &cell(first)), [sam]);
        assert_eq!(all("f8995", &cell(first + 1)), ["900-00-0002"]);
        assert_eq!(all("f8995", &cell(first + 2)), [wanted]);
    }
}

/// A business with high costs can have more of the tax than it has profit: 500 - 1,087.
#[test]
fn form_8995_shows_a_business_below_zero() {
    let mut saved = with_business_details(include_str!(
        "../../../cases/us-ma-2025-couple-job-and-two-businesses.json"
    ));
    let businesses = &mut saved["household"]["businesses"]["items"];
    for (at, receipts, cost) in [(0, "60000", "59500"), (1, "20000", "0")] {
        let business = &mut businesses[at];
        business["receipts"] = receipts.into();
        business["uses_home_office"] = false.into();
        let costs = business["costs"]["items"].as_array_mut().unwrap();
        costs.truncate(1);
        costs[0]["amount"] = cost.into();
    }
    let fields = [
        "Table[0].Row1i[0].f1_05[0]",
        "Table[0].Row1ii[0].f1_08[0]",
        "Line2_ReadOrder[0].f1_18[0]",
    ]
    .map(|name| format!("topmostSubform[0].Page1[0].{name}"));
    let fields: Vec<_> = fields.iter().map(String::as_str).collect();
    assert_eq!(
        texts(&saved, "us/2025/f8995", &fields),
        ["(587)", "19638", "19051"]
    );
}

#[test]
fn someone_without_mileage_records_still_gets_their_form() {
    let mut saved = with_business_details(include_str!(
        "../../../cases/us-2023-single-self-employed-standard-mileage.json"
    ));
    let business = &mut saved["household"]["businesses"]["items"][0];
    business["has_mileage_records"] = false.into();
    business
        .as_object_mut()
        .unwrap()
        .remove("mileage_records_are_written");
    let path = "us/2023/f1040sc";
    let made = pdf(
        &saved.to_string(),
        "f1040sc",
        "return/r1",
        false,
        blank(path),
    )
    .unwrap();
    let checked: Vec<_> = (shown(&made, "topmostSubform[0].Page2[0].").into_iter())
        .filter(|(name, _)| name.starts_with("c2_7") || name.starts_with("c2_8"))
        .collect();
    assert_eq!(checked, [("c2_7[1]".to_owned(), "X 2".to_owned())]);
}

/// Each name is the field that was seen on that line of Massachusetts's own Schedule C.
#[test]
fn a_business_in_massachusetts_fills_in_schedule_c() {
    let couple = with_business_details(include_str!(
        "../../../cases/us-ma-2024-couple-one-self-employed.json"
    ));
    let lines = [
        ("First Name", "Sam"),
        ("social security number of proprietor", "900000002"),
        ("principal business code (from u.s. schedule c)", "541400"),
        ("Fill in accounting method:", "X Cash"),
        ("Checkbox1", "X Yes"), // Materially participated
        ("Checkbox2", "X Yes"), // Started this year
        ("Checkbox3", "X Yes"), // Payments on Form 1099
        ("Checkbox4", ""),      // Losses from earlier years
        ("Line 1 a. Gross receipts or sales", "16481"),
        ("Line 1 = 1a - 1b", "16481"),
        ("Line 9 a. Commissions and fees", "1240"),
        ("Line 9. b. Contract Labor", "1860"),
        ("line 9. = 9a + 9b", "3100"),
        ("Line 18. = 18a + 18b", "1515"),
        ("Line 19. Repairs and maintenance", ""),
        ("Line 27. Total expenses. Add lines 6 through 26", "5703"),
        ("Line 34. Profit from line 31", "10778"),
    ];
    let (names, wanted): (Vec<_>, Vec<_>) = lines.into_iter().unzip();
    assert_eq!(texts(&couple, "ma/2024/schc", &names), wanted);

    let lines = [
        (
            "line 6a. Business/profession income or loss. Enclose Schedule C",
            "10778",
        ),
        ("fill in box if line 6a is a loss", ""),
    ];
    let (names, wanted): (Vec<_>, Vec<_>) = lines.into_iter().unzip();
    assert_eq!(texts(&couple, "ma/2024/form1", &names), wanted);

    for (case, path, profit, cash, amount) in [
        (
            include_str!("../../../cases/us-ma-2023-single-job-and-self-employed.json"),
            "ma/2023/schc",
            "Profit from line 31",
            ("Fill in accounting Method", "X Choice1"),
            "3692",
        ),
        (
            include_str!("../../../cases/us-ma-2025-single-self-employed.json"),
            "ma/2025/schc",
            "Line 34 Profit from line 31",
            ("Fill in accounting method", "X Cash"),
            "49545",
        ),
    ] {
        let saved = with_business_details(case);
        assert_eq!(texts(&saved, path, &[profit, cash.0]), [amount, cash.1]);
    }
}

/// The fields were seen beside these lines when the page was drawn. The invented office and home are
/// 250 and 1,100 square feet.
#[test]
fn a_home_office_goes_on_both_schedules() {
    let mut saved = with_business_details(include_str!(
        "../../../cases/us-ma-2024-couple-one-self-employed.json"
    ));
    let business = &mut saved["household"]["businesses"]["items"][0];
    business["uses_home_office"] = true.into();
    business["has_unusual_home_office"] = false.into();
    business["office_square_feet"] = 250.into();
    business["home_square_feet"] = 1_100.into();
    let federal = [
        "f1_42[0]",
        "Line30_ReadOrder[0].f1_43[0]",
        "Line30_ReadOrder[0].f1_44[0]",
        "f1_45[0]",
        "f1_46[0]",
    ]
    .map(|name| format!("topmostSubform[0].Page1[0].{name}"));
    let federal: Vec<_> = federal.iter().map(String::as_str).collect();
    assert_eq!(
        texts(&saved, "us/2024/f1040sc", &federal),
        ["10778", "1100", "250", "1250", "9528"]
    );
    let state = [
        "Line 28 Tentative profit or loss. Subtract line 27 from line 5",
        "Line 29. Expenses for business use of your home",
        "Line 31. Profit or loss. Subtract total of line 29 and 30 from line 28. If a profit enter here and on line 34",
    ];
    assert_eq!(
        texts(&saved, "ma/2024/schc", &state),
        ["10778", "1250", "9528"]
    );
}

/// Form IT-2's instructions say not to fill in more records for "more than one other state for the same
/// wages". Pennsylvania took tax and Florida didn't.
#[test]
fn a_w2_with_two_other_states_shows_the_one_that_took_tax() {
    let case = include_str!("../../../cases/us-ny-2025-single-taxed-by-three-states.json");
    let mut with: Reply = serde_json::from_str(&saved(case)).unwrap();
    for florida_first in [false, true] {
        if florida_first {
            let rows = &mut with["household"]["w2s"]["items"][2]["states"]["items"];
            rows.as_array_mut().unwrap().reverse();
        }
        let saved = with.to_string();
        let status = status(&saved, "it2");
        assert_eq!(status["ready"], true, "{status}");
        let pdf = pdf(&saved, "it2", "return/r1", false, blank("ny/2025/it2")).unwrap();
        let second = shown(&pdf, "Copy 2.");
        let has = |name: &str, value: &str| {
            let wanted = (name.to_owned(), value.to_owned());
            second.contains(&wanted)
        };
        assert!(has("Box_15b", "PA") && has("Box_16b", "14206") && has("Box_17b", "436"));
        assert!(
            has("Box_16a", "22309") && has("Box_17a", "871"),
            "{second:?}"
        );
        assert!(!second.iter().any(|(name, _)| name.starts_with("2_")));
    }
    // If both took tax, the form can't show one of them, and doesn't leave it out quietly.
    let rows = &mut with["household"]["w2s"]["items"][2]["states"]["items"];
    for row in rows.as_array_mut().unwrap() {
        row["withheld"] = "5.00".into();
    }
    let status = status(&with.to_string(), "it2");
    assert_eq!(status["ready"], false);
    let problems = status["problems"].to_string();
    assert!(problems.contains("more of these than the form has rows"));
}

/// Line 29's instructions: fill in a form for each state, and put the total of the others' line 28 on
/// one of them, which goes on to line 34. The amounts are from the blind-worked case.
#[test]
fn new_york_gets_a_form_for_each_state_and_the_total_on_the_first() {
    let case = include_str!("../../../cases/us-ny-2025-single-taxed-by-three-states.json");
    let saved = saved(case);
    let status = status(&saved, "it112r");
    assert_eq!(status["ready"], true, "{status}");
    let pdf = pdf(
        &saved,
        "it112r",
        "return/r1",
        false,
        blank("ny/2025/it112r"),
    )
    .unwrap();
    for (copy, state, tax, limit, credit) in [
        ("", "NJ", "1185", "1515", "1185"),
        ("Copy 2.", "CT", "1371", "1331", "1331"),
        ("Copy 3.", "PA", "436", "676", "436"),
    ] {
        let all = shown(&pdf, copy);
        let on = |field: &str| {
            let name = field.to_owned();
            let found = all.iter().find(|(known, _)| *known == name);
            found.map(|(_, value)| value.as_str())
        };
        assert_eq!(on("line 23R"), Some(state), "{all:?}");
        assert_eq!(on("24 dollarsR"), Some(tax));
        assert_eq!(on("27 dollarsR"), Some(limit));
        assert_eq!(on("28 dollarsR"), Some(credit));
        // What is about the whole return is the same on each.
        assert!(on("18a dollarsR").is_some() && on("25 dollarsR") == Some("3870"));
        let first = copy.is_empty();
        assert_eq!(on("29 dollarsR"), first.then_some("1767"));
        assert_eq!(on("30 dollarsR"), first.then_some("2952"));
        assert_eq!(on("34 dollarsR"), first.then_some("2952"));
    }
    assert!(shown(&pdf, "Copy 4.").is_empty());
}

/// The fields have no names of their own in 2023. These were seen in the first row when it was drawn.
#[test]
fn schedule_ojc_names_the_other_state() {
    let case = include_str!("../../../cases/us-ma-2023-single-works-in-maine-bank-interest.json");
    let expected = [("Text4", "ME"), ("Text5", "44228"), ("Text6", "2043")];
    check(case, "ma/2023/schojc", &expected);
}

/// One row for each state, from the top.
#[test]
fn schedule_ojc_has_a_row_for_each_state() {
    let case = include_str!("../../../cases/us-ma-2025-single-taxed-by-three-states.json");
    let saved = saved(case);
    let pdf = pdf(
        &saved,
        "schojc",
        "return/r1",
        false,
        blank("ma/2025/schojc"),
    )
    .unwrap();
    for (row, state, tax) in [("1", "ME", "875"), ("2", "CT", "733"), ("3", "NY", "597")] {
        let all = shown(&pdf, &format!("row {row}. "));
        let has = |start: &str, value: &str| {
            let mut found = all.iter().filter(|(name, _)| name.starts_with(start));
            found.any(|(_, known)| known == value)
        };
        assert!(has("Two-letter", state) && has("Total", tax), "{all:?}");
        assert!(all.iter().any(|(name, _)| name.starts_with("Amount")));
    }
    assert!(shown(&pdf, "row 4. ").is_empty());
}
