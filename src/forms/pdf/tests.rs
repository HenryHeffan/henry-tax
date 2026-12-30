use super::*;

const FORM_1040: &[u8] = include_bytes!("../../../forms-src/us/2025/f1040.pdf");
const IT_201: &[u8] = include_bytes!("../../../forms-src/ny/2025/it201.pdf");
const WAGES: &str = "topmostSubform[0].Page1[0].f1_47[0]";
const SINGLE: &str = "topmostSubform[0].Page1[0].Checkbox_ReadOrder[0].c1_8[0]";
// Has the same last part as the box for a single filer.
const HEAD_OF_HOUSEHOLD: &str = "topmostSubform[0].Page1[0].c1_8[0]";

fn put(name: &str, text: &str) -> (String, Put) {
    (name.into(), Put::Text(text.into()))
}

fn mark(name: &str, state: &str) -> (String, Put) {
    (name.into(), Put::Check(state.into()))
}

fn shown(pdf: &[u8]) -> Vec<(String, Put)> {
    let fields = fields(pdf).unwrap().into_iter();
    fields
        .filter_map(|(name, field)| Some((name, field.value?)))
        .collect()
}

#[test]
fn what_is_written_is_read_back_and_nothing_else_changes() {
    assert_eq!(shown(FORM_1040), []);
    let values = [mark(SINGLE, "1"), put(WAGES, "67125")];
    let pdf = fill(FORM_1040, &[values.to_vec()], None).unwrap();
    assert_eq!(shown(&pdf), values);
    assert_eq!(fields(&pdf).unwrap()[HEAD_OF_HOUSEHOLD].value, None);
    // The same values always make the same file.
    assert_eq!(fill(FORM_1040, &[values.to_vec()], None).unwrap(), pdf);
}

#[test]
fn one_of_several_boxes_is_marked() {
    let pdf = fill(IT_201, &[vec![mark("Itemized", "no")]], None).unwrap();
    assert_eq!(shown(&pdf), [mark("Itemized", "no")]);
    let document = load(&pdf).unwrap();
    let field = &raw_fields(&document).unwrap()["Itemized"];
    let shows: Vec<_> = (field.widgets.iter())
        .map(|widget| name_of(document.get_dictionary(*widget).unwrap(), b"AS"))
        .collect();
    assert_eq!(shows, [Some("Off".into()), Some("no".into())]);
}

#[test]
fn text_shows_wherever_the_field_does() {
    let pdf = fill(IT_201, &[vec![put("TP_SSN", "000000000")]], None).unwrap();
    let document = load(&pdf).unwrap();
    let field = &raw_fields(&document).unwrap()["TP_SSN"];
    assert_eq!(field.widgets.len(), 4);
    for widget in &field.widgets {
        let looks = document.get_dictionary(*widget).unwrap().get(b"AP");
        let look = looks.and_then(|looks| resolve(&document, looks).as_dict()?.get(b"N"));
        let look = resolve(&document, look.unwrap()).as_stream().unwrap();
        let drawn = String::from_utf8(look.get_plain_content().unwrap()).unwrap();
        assert!(drawn.contains("<303030303030303030> Tj"), "{drawn}");
    }
}

#[test]
fn mistakes_are_errors() {
    let long = "9".repeat(40);
    for (value, expected) in [
        (put("f1_47[0]", "1"), "the PDF has no field `f1_47[0]`"),
        (put(SINGLE, "1"), "isn't a text field"),
        (mark(WAGES, "1"), "isn't a box to mark"),
        (mark(SINGLE, "Off"), "has 0 boxes called `Off`"),
        (mark(SINGLE, "2"), "has 0 boxes called `2`"),
        (put(WAGES, &long), "doesn't fit"),
        (put(WAGES, "\u{4e00}"), "can't write"),
        (
            put("topmostSubform[0].Page1[0].f1_03[0]", "2025"),
            "is too long",
        ),
    ] {
        let error = fill(FORM_1040, &[vec![value]], None).unwrap_err();
        assert!(error.contains(expected), "{error}");
    }
    let twice = [vec![put(WAGES, "1"), put(WAGES, "2")]];
    assert!(fill(FORM_1040, &twice, None).is_err());
    for broken in [&b""[..], b"%PDF-1.7", &FORM_1040[..5_000]] {
        assert!(fill(broken, &[Vec::new()], None).is_err());
    }
}

#[test]
fn nothing_active_is_left() {
    for (form, pages) in [(FORM_1040, 2), (IT_201, 4)] {
        let pdf = fill(form, &[Vec::new()], Some("Draft, do not file")).unwrap();
        let document = load(&pdf).unwrap();
        for object in document.objects.values() {
            let Ok(dictionary) = object.as_dict() else {
                continue;
            };
            for key in ["XFA", "SigFlags", "Perms", "JavaScript", "JS", "AA"] {
                assert!(!dictionary.has(key.as_bytes()), "{key}");
            }
        }
        // The stamp is on every page.
        let hex = "44726166742c20646f206e6f742066696c65";
        let all: Vec<ObjectId> = document.page_iter().collect();
        assert_eq!(all.len(), pages);
        for page in all {
            let content = String::from_utf8_lossy(&document.get_page_content(page)).into_owned();
            assert!(content.contains(hex));
        }
        // There is no stamp without asking for one.
        let pdf = fill(form, &[Vec::new()], None).unwrap();
        let document = load(&pdf).unwrap();
        let first = document.page_iter().next().unwrap();
        assert!(!String::from_utf8_lossy(&document.get_page_content(first)).contains(hex));
    }
}

#[test]
fn numbers_are_read_exactly() {
    for (text, expected) in [
        ("8.00", Some(800)),
        ("5.6", Some(560)),
        ("-480.0019", Some(-48_000)),
        (".5", Some(50)),
        ("12", Some(1_200)),
        ("", None),
        ("1e3", None),
        ("1.2.3", None),
    ] {
        assert_eq!(hundredths(text), expected, "{text}");
    }
}

/// New York's IT-2 for 2023 leaves the size to us, and doesn't give the widths of its font.
#[test]
fn text_is_made_to_fit_when_the_form_does_not_say_how_large_it_is() {
    const IT_2: &[u8] = include_bytes!("../../../forms-src/ny/2023/it2.pdf");
    // The label beside an amount in box 14, which is 94 points wide.
    const LABEL: &str = "Page 1 Zone 65";
    let drawn = |label: &str| -> Result<String, String> {
        let pdf = fill(IT_2, &[vec![put(LABEL, label)]], None)?;
        assert_eq!(shown(&pdf), [put(LABEL, label)]);
        let document = load(&pdf)?;
        let widget = raw_fields(&document)?[LABEL].widgets[0];
        let looks = document.get_dictionary(widget).unwrap().get(b"AP").unwrap();
        let look = resolve(&document, looks)
            .as_dict()
            .unwrap()
            .get(b"N")
            .unwrap();
        let look = resolve(&document, look).as_stream().unwrap();
        let content = look.get_plain_content().unwrap();
        Ok(String::from_utf8(content).unwrap())
    };
    assert!(drawn("DUES").unwrap().contains("/F 1000 Tf"));
    let long = drawn("NYPFL AND NYSDI 2023").unwrap();
    assert!(
        !long.contains("/F 1000 Tf") && !long.contains("/F 600 Tf"),
        "{long}"
    );
    let error = drawn(&"A LABEL THAT GOES ON ".repeat(3)).unwrap_err();
    assert!(error.contains("doesn't fit"), "{error}");
}

/// Everything drawn on a page, in the order it is drawn, with the drawings inside it.
fn drawn_on(pdf: &[u8], page: u32) -> String {
    let document = load(pdf).unwrap();
    let page = document.get_pages()[&page];
    let resources = inherited(&document, page, b"Resources").unwrap();
    let looks = resources.as_dict().unwrap().get(b"XObject").unwrap();
    let looks = resolve(&document, looks).as_dict().unwrap();
    let ours = looks
        .iter()
        .filter(|(name, _)| name.starts_with(b"HenryTax"));
    ours.map(|(_, look)| {
        let look = resolve(&document, look).as_stream().unwrap();
        let content = look.get_plain_content().unwrap();
        String::from_utf8_lossy(&content).into_owned()
    })
    .collect()
}

#[test]
fn a_file_to_print_has_no_fields() {
    let hex = |text: &str| -> String { text.bytes().map(|byte| format!("{byte:02x}")).collect() };
    let first = [vec![put(WAGES, "51234"), mark(SINGLE, "1")]];
    let it_2 = include_bytes!("../../../forms-src/ny/2023/it2.pdf").as_slice();
    let label = "Page 1 Zone 65";
    let second = [vec![put(label, "DUES")], vec![put(label, "OTHER")]];
    let pdf = bind(&[(FORM_1040, &first), (it_2, &second)], None).unwrap();

    let document = load(&pdf).unwrap();
    let catalog = document.catalog().unwrap();
    assert!(form_id(&document).is_err());
    let count = |pdf: &[u8]| load(pdf).unwrap().get_pages().len();
    let own = u32::try_from(count(FORM_1040)).unwrap();
    assert_eq!(
        document.get_pages().len(),
        count(FORM_1040) + 2 * count(it_2)
    );
    for page in document.page_iter() {
        let about = document.get_dictionary(page).unwrap();
        for id in references(&document, about, b"Annots") {
            let about = document.get_dictionary(id).unwrap();
            assert_ne!(name_of(about, b"Subtype").as_deref(), Some("Widget"));
        }
    }
    assert!(drawn_on(&pdf, 1).contains(&hex("51234")));
    assert!(drawn_on(&pdf, own + 1).contains(&hex("DUES")));
    assert!(drawn_on(&pdf, own + 3).contains(&hex("OTHER")));

    // This form has a layer that doesn't show. Each copy still says so.
    let layers = resolve(&document, catalog.get(b"OCProperties").unwrap());
    let shown = resolve(&document, layers.as_dict().unwrap().get(b"D").unwrap());
    let hidden = references(&document, shown.as_dict().unwrap(), b"OFF");
    assert_eq!(hidden.len(), 2);
    assert!(bind(&[], None).is_err());
}

/// The paper's own lines are after the third and fifth digits, at 500.4 and 522 points. The field starts
/// at 469 points, and its nine equal places would put digits on the lines.
#[test]
fn a_social_security_number_fits_between_the_lines_of_its_box() {
    const NUMBER: &str = "topmostSubform[0].Page1[0].f1_16[0]";
    let spaced = Put::Spaced {
        text: "900123456".into(),
        apart: 1_070,
    };
    let pdf = fill(FORM_1040, &[vec![(NUMBER.into(), spaced)]], None).unwrap();
    assert_eq!(shown(&pdf), [put(NUMBER, "900123456")]);
    let document = load(&pdf).unwrap();
    let field = &raw_fields(&document).unwrap()[NUMBER];
    let looks = document
        .get_dictionary(field.widgets[0])
        .unwrap()
        .get(b"AP");
    let look = looks.and_then(|looks| resolve(&document, looks).as_dict()?.get(b"N"));
    let look = resolve(&document, look.unwrap()).as_stream().unwrap();
    let drawn = String::from_utf8(look.get_plain_content().unwrap()).unwrap();
    let starts: Vec<i64> = drawn
        .lines()
        .filter_map(|line| {
            line.strip_prefix("1 0 0 1 ")?
                .split(' ')
                .next()?
                .parse()
                .ok()
        })
        .collect();
    assert_eq!(starts.len(), 9, "{drawn}");
    // No digit is wider than 7 points.
    for (before, line, after) in [(2, 3_140, 3), (4, 5_300, 5)] {
        assert!(starts[before] + 700 < line + 100, "{drawn}");
        assert!(starts[after] > line, "{drawn}");
    }
}
