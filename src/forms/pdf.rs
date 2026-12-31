//! Fills in the fields of a PDF form, and reads them back.
//!
//! Knows nothing about tax. The rest of the library never touches the PDF library, so that it can
//! be replaced. `docs/decisions/pdf-library.md` says why it was chosen.

use std::collections::BTreeMap;

use lopdf::{Dictionary, Document, Object, ObjectId, SaveOptions, Stream, StringFormat};

/// What to put in a field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Put {
    Text(String),
    /// Text with this many hundredths of a point for each character, from the left of the field.
    Spaced {
        text: String,
        apart: i64,
    },
    /// Mark the box that has this name in the PDF. Fields with several boxes give each one a name.
    Check(String),
    /// Text where there is no field, in points from the bottom left corner of a page.
    Drawn {
        page: usize,
        x: i64,
        y: i64,
        text: String,
    },
}

/// A field that the form has.
#[cfg(test)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub kind: FieldKind,
    /// What is in it now. `None` if it is empty.
    pub value: Option<Put>,
}

#[cfg(test)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldKind {
    Text {
        max_length: Option<usize>,
    },
    /// The name of each box.
    Boxes(Vec<String>),
    Other,
}

/// Every field, by its full name.
#[cfg(test)]
pub fn fields(pdf: &[u8]) -> Result<BTreeMap<String, Field>, String> {
    let document = load(pdf)?;
    let raw = raw_fields(&document)?;
    Ok(raw
        .into_iter()
        .map(|(name, raw)| (name, raw.describe(&document)))
        .collect())
}

#[cfg(test)]
pub fn pages(pdf: &[u8]) -> Result<usize, String> {
    Ok(load(pdf)?.page_iter().count())
}

/// What the PDF says it is called, and how many pages it has.
#[cfg(test)]
pub fn title(pdf: &[u8]) -> Result<(String, usize), String> {
    let document = load(pdf)?;
    let about = document.trailer.get(b"Info").map_err(text)?;
    let about = resolve(&document, about).as_dict().map_err(text)?;
    let title = resolve(&document, about.get(b"Title").map_err(text)?);
    let title = lopdf::decode_text_string(title).map_err(text)?;
    Ok((title, document.page_iter().count()))
}

/// Fills in fields. With `stamp`, writes that across every page.
///
/// Each of `copies` is the values on one copy of the form. All of them go in one file, where the
/// fields of the second are inside one called `Copy 2`, and so on.
///
/// Fails if any field isn't there, is given twice, or can't hold its value, so that nothing is
/// ever left out quietly.
pub fn fill(
    pdf: &[u8],
    copies: &[Vec<(String, Put)>],
    stamp: Option<&str>,
) -> Result<Vec<u8>, String> {
    finish(filled_copies(pdf, copies)?, stamp)
}

/// What to put in one copy of a form, by the name of each field.
type Values = Vec<(String, Put)>;

/// Several filled forms as one file to print, in this order. Everything we filled in becomes part of
/// the page, so there is nothing left to edit.
pub fn bind(forms: &[(&[u8], &[Values])], stamp: Option<&str>) -> Result<Vec<u8>, String> {
    let mut all: Option<Document> = None;
    for (pdf, copies) in forms {
        let mut document = filled_copies(pdf, copies)?;
        flatten(&mut document)?;
        match &mut all {
            Some(all) => {
                add_pages(all, document)?;
            }
            None => all = Some(document),
        }
    }
    finish(all.ok_or("there are no forms to print")?, stamp)
}

fn finish(mut document: Document, stamp: Option<&str>) -> Result<Vec<u8>, String> {
    if let Some(stamp) = stamp {
        stamp_pages(&mut document, stamp)?;
    }
    remove_active_parts(&mut document)?;
    // What nothing refers to any more, such as the XFA copy of the form.
    document.prune_objects();
    let options = SaveOptions::builder()
        .use_object_streams(true)
        .use_xref_streams(true)
        .build();
    let mut saved = Vec::new();
    document
        .save_with_options(&mut saved, options)
        .map_err(|error| format!("the PDF can't be written: {error}"))?;
    Ok(saved)
}

fn filled_copies(pdf: &[u8], copies: &[Vec<(String, Put)>]) -> Result<Document, String> {
    let (first, others) = copies.split_first().ok_or("there is nothing to fill in")?;
    let mut document = filled(pdf, first)?;
    for (number, values) in (2..).zip(others) {
        add_copy(&mut document, filled(pdf, values)?, number)?;
    }
    Ok(document)
}

fn filled(pdf: &[u8], values: &[(String, Put)]) -> Result<Document, String> {
    let mut document = load(pdf)?;
    let mut raw = raw_fields(&document)?;
    for (name, put) in values {
        if let Put::Drawn { page, x, y, text } = put {
            write_at(&mut document, *page, (*x, *y), text)?;
            continue;
        }
        let field = raw
            .remove(name)
            .ok_or_else(|| format!("the PDF has no field `{name}`, or it was filled twice"))?;
        let filled = match put {
            Put::Text(text) => write_text(&mut document, &field, text, None),
            Put::Spaced { text, apart } => write_text(&mut document, &field, text, Some(*apart)),
            Put::Check(state) => check(&mut document, &field, state),
            Put::Drawn { .. } => Ok(()),
        };
        filled.map_err(|error| format!("field `{name}`: {error}"))?;
    }
    Ok(document)
}

/// Adds the pages and fields of another copy of the same form to the end of a file.
fn add_copy(document: &mut Document, copy: Document, number: usize) -> Result<(), String> {
    let fields = add_pages(document, copy)?;

    // The copy's fields have the same names as the first one's, so they go inside another.
    let kids = fields.iter().copied().map(Object::Reference).collect();
    let holder = document.add_object(Dictionary::from_iter([
        ("T", Object::string_literal(format!("Copy {number}"))),
        ("Kids", Object::Array(kids)),
    ]));
    for field in fields {
        dictionary_mut(document, field)?.set("Parent", holder);
    }
    let form = form_id(document)?;
    append(document, form, "Fields", &[holder])
}

/// Adds the pages of another file to the end of this one. Returns the other's outermost fields, which
/// aren't among this one's yet.
fn add_pages(document: &mut Document, mut other: Document) -> Result<Vec<ObjectId>, String> {
    other.renumber_objects_with(document.max_id + 1);
    let pages: Vec<ObjectId> = other.page_iter().collect();
    let fields = form_id(&other).and_then(|form| {
        let form = other.get_dictionary(form).map_err(text)?;
        Ok(references(&other, form, b"Fields"))
    });
    let layers = layers(&other);

    let tree = document
        .catalog()
        .and_then(|catalog| catalog.get(b"Pages")?.as_reference());
    let tree = tree.map_err(text)?;
    for page in &pages {
        // What a page inherits stays behind with the pages it was inside.
        for key in [&b"Resources"[..], b"MediaBox", b"CropBox", b"Rotate"] {
            if let Some(value) = inherited(&other, *page, key) {
                dictionary_mut(&mut other, *page)?.set(key, value);
            }
        }
        let page = dictionary_mut(&mut other, *page)?;
        page.set("Parent", tree);
        // Its place in the outline for screen readers, which doesn't come along.
        page.remove(b"StructParents");
    }
    document.max_id = other.max_id;
    document.objects.extend(other.objects);
    append(document, tree, "Kids", &pages)?;
    let count = document.get_pages().len();
    let count = i64::try_from(count).map_err(text)?;
    dictionary_mut(document, tree)?.set("Count", count);
    if let Some(layers) = layers {
        add_layers(document, layers)?;
    }
    Ok(fields.unwrap_or_default())
}

/// The file's list of layers, and which are hidden. Without it, every layer shows.
fn layers(document: &Document) -> Option<Dictionary> {
    let all = document.catalog().ok()?.get(b"OCProperties").ok()?;
    let mut all = resolve(document, all).as_dict().ok()?.clone();
    for (key, inside) in [(&b"OCGs"[..], false), (b"D", true)] {
        let found = resolve(document, all.get(key).ok()?).clone();
        debug_assert_eq!(found.as_dict().is_ok(), inside);
        all.set(key, found);
    }
    Some(all)
}

fn add_layers(document: &mut Document, more: Dictionary) -> Result<(), String> {
    let joined = match layers(document) {
        None => more,
        Some(mut all) => {
            join(document, &mut all, &more, b"OCGs");
            let mut shown = all
                .get(b"D")
                .and_then(Object::as_dict)
                .map_err(text)?
                .clone();
            let others = more.get(b"D").and_then(Object::as_dict).map_err(text)?;
            // Which are hidden, which show, and which depend on whether it is printed.
            for key in [&b"OFF"[..], b"ON", b"AS"] {
                join(document, &mut shown, others, key);
            }
            all.set("D", shown);
            all
        }
    };
    let catalog = document.catalog_mut().map_err(text)?;
    catalog.set("OCProperties", joined);
    Ok(())
}

/// Adds everything in one dictionary's array to the same array in another.
fn join(document: &Document, to: &mut Dictionary, from: &Dictionary, key: &[u8]) {
    let list = |holder: &Dictionary| {
        let list = holder.get(key).map(|list| resolve(document, list));
        list.and_then(Object::as_array).cloned().unwrap_or_default()
    };
    let mut all = list(to);
    all.extend(list(from));
    if !all.is_empty() {
        to.set(key, all);
    }
}

/// Makes what is in the fields part of each page, and removes the fields.
fn flatten(document: &mut Document) -> Result<(), String> {
    let pages: Vec<ObjectId> = document.page_iter().collect();
    for page in pages {
        let about = document.get_dictionary(page).map_err(text)?;
        let (widgets, others): (Vec<_>, Vec<_>) = references(document, about, b"Annots")
            .into_iter()
            .partition(|id| {
                let about = document.get_dictionary(*id);
                about.is_ok_and(|about| name_of(about, b"Subtype").as_deref() == Some("Widget"))
            });
        let mut drawing = String::from("Q\n");
        let mut looks = Dictionary::new();
        for (number, widget) in widgets.into_iter().enumerate() {
            if let Some(look) = shown_look(document, widget)? {
                let name = format!("HenryTax{number}");
                drawing.push_str(&placed_look(document, widget, look, &name)?);
                let about = document
                    .get_object_mut(look)
                    .and_then(Object::as_stream_mut);
                let about = &mut about.map_err(text)?.dict;
                about.set("Type", Object::from("XObject"));
                about.set("Subtype", Object::from("Form"));
                looks.set(name, look);
            }
        }
        let others = others.into_iter().map(Object::Reference).collect();
        dictionary_mut(document, page)?.set("Annots", Object::Array(others));
        draw_over(document, page, drawing, b"XObject", &looks)?;
    }
    let catalog = document.catalog_mut().map_err(text)?;
    // The outline for screen readers still has the fields in it.
    for key in ["AcroForm", "StructTreeRoot", "MarkInfo"] {
        catalog.remove(key.as_bytes());
    }
    Ok(())
}

/// How a field looks now, unless it is hidden or empty.
fn shown_look(document: &Document, widget: ObjectId) -> Result<Option<ObjectId>, String> {
    const HIDDEN: i64 = 1 << 1;

    let about = document.get_dictionary(widget).map_err(text)?;
    let flags = about.get(b"F").and_then(Object::as_i64).unwrap_or(0);
    let looks = about.get(b"AP").map(|looks| resolve(document, looks));
    let Ok(looks) = looks.and_then(Object::as_dict) else {
        return Ok(None);
    };
    let Ok(look) = looks.get(b"N") else {
        return Ok(None);
    };
    if flags & HIDDEN != 0 {
        return Ok(None);
    }
    // A box to mark has a look for each state.
    let look = match resolve(document, look) {
        Object::Dictionary(states) => {
            let state = name_of(about, b"AS").filter(|state| state != "Off");
            let Some(state) = state else {
                return Ok(None);
            };
            states.get(&to_name(&state)?).map_err(text)?
        }
        _ => look,
    };
    let id = look.as_reference();
    Ok(Some(id.map_err(|_| "a field's look isn't on its own")?))
}

/// The drawing commands that put a field's look where the field is.
fn placed_look(
    document: &Document,
    widget: ObjectId,
    look: ObjectId,
    name: &str,
) -> Result<String, String> {
    let to = corners(document, widget, b"Rect")?;
    let from = corners(document, look, b"BBox")?;
    let turned = document.get_object(look).and_then(Object::as_stream);
    let turned = turned.map_err(text)?.dict.get(b"Matrix");
    let turned = turned.and_then(Object::as_array).ok();
    let plain = [100, 0, 0, 100, 0, 0].map(Some);
    if turned.is_some_and(|turned| !turned.iter().map(points).eq(plain)) {
        return Err("a field's look is turned".into());
    }
    let (width, height) = (from[2] - from[0], from[3] - from[1]);
    // In millionths, so that every number is whole.
    let across = (to[2] - to[0]) * 1_000_000 / width;
    let up = (to[3] - to[1]) * 1_000_000 / height;
    let x = to[0] * 10_000 - from[0] * across / 100;
    let y = to[1] * 10_000 - from[1] * up / 100;
    let [across, up, x, y] = [across, up, x, y].map(millionths);
    Ok(format!("q {across} 0 0 {up} {x} {y} cm /{name} Do Q\n"))
}

fn millionths(number: i64) -> String {
    let sign = if number < 0 { "-" } else { "" };
    let number = number.unsigned_abs();
    format!("{sign}{}.{:06}", number / 1_000_000, number % 1_000_000)
}

/// Adds references to the end of an array.
fn append(
    document: &mut Document,
    id: ObjectId,
    key: &str,
    new: &[ObjectId],
) -> Result<(), String> {
    let list = document.get_dictionary(id).map_err(text)?;
    let mut list = references(document, list, key.as_bytes());
    list.extend(new);
    let list: Vec<Object> = list.into_iter().map(Object::Reference).collect();
    dictionary_mut(document, id)?.set(key, list);
    Ok(())
}

fn load(pdf: &[u8]) -> Result<Document, String> {
    let document = Document::load_mem(pdf).map_err(|error| format!("not a usable PDF: {error}"))?;
    if document.is_encrypted() || document.was_encrypted() {
        return Err("the PDF is encrypted".into());
    }
    Ok(document)
}

/// Removes everything that could show or do something other than what we filled in:
///
/// - XFA is a second copy of an IRS form. Viewers that understand it ignore our values.
/// - The usage rights signature no longer matches, and some viewers then refuse the file.
/// - Scripts reformat fields, and on IRS forms offer to fetch updates from Adobe.
fn remove_active_parts(document: &mut Document) -> Result<(), String> {
    // A form that was made part of its pages has none of these.
    if let Ok(form) = form_id(document) {
        let form = dictionary_mut(document, form)?;
        for key in ["XFA", "SigFlags", "CO", "NeedAppearances"] {
            form.remove(key.as_bytes());
        }
    }
    let catalog = document.catalog_mut().map_err(text)?;
    for key in ["Perms", "OpenAction", "AA"] {
        catalog.remove(key.as_bytes());
    }
    let names = catalog.get(b"Names").ok().cloned();
    if let Some(names) = names {
        let mut names = resolve(document, &names).as_dict().map_err(text)?.clone();
        names.remove(b"JavaScript");
        document.catalog_mut().map_err(text)?.set("Names", names);
    }
    for object in document.objects.values_mut() {
        if let Object::Dictionary(dictionary) = object {
            // Only pages and fields have additional actions.
            dictionary.remove(b"AA");
            let script = |action: &Object| {
                action
                    .as_dict()
                    .is_ok_and(|action| name_of(action, b"S").as_deref() == Some("JavaScript"))
            };
            if dictionary.get(b"A").is_ok_and(script) {
                dictionary.remove(b"A");
            }
        }
    }
    Ok(())
}

/// A field as it is in the file. A field can show in several places, each a widget.
struct RawField {
    id: ObjectId,
    widgets: Vec<ObjectId>,
    /// Its own entries, and those it inherits.
    entries: Dictionary,
}

/// The entries that a field inherits from the fields it is inside.
const INHERITED: &[&[u8]] = &[b"FT", b"Ff", b"V", b"MaxLen", b"DA", b"Q"];

impl RawField {
    #[cfg(test)]
    fn describe(&self, document: &Document) -> Field {
        let value = self.entries.get(b"V").ok();
        let value = value.map(|value| resolve(document, value));
        match name_of(&self.entries, b"FT").as_deref() {
            Some("Tx") => Field {
                kind: FieldKind::Text {
                    max_length: self.whole(b"MaxLen").and_then(|max| max.try_into().ok()),
                },
                value: match value {
                    Some(Object::String(bytes, _)) if !bytes.is_empty() => {
                        Some(Put::Text(from_latin_1(bytes)))
                    }
                    _ => None,
                },
            },
            Some("Btn") => Field {
                kind: FieldKind::Boxes(
                    (self.widgets.iter())
                        .flat_map(|widget| states(document, *widget))
                        .collect(),
                ),
                value: match value {
                    Some(Object::Name(name)) if name != b"Off" => {
                        Some(Put::Check(from_latin_1(name)))
                    }
                    _ => None,
                },
            },
            _ => Field {
                kind: FieldKind::Other,
                value: None,
            },
        }
    }

    fn whole(&self, key: &[u8]) -> Option<i64> {
        self.entries.get(key).ok()?.as_i64().ok()
    }
}

/// The form's fields, by full name.
fn raw_fields(document: &Document) -> Result<BTreeMap<String, RawField>, String> {
    // Far more than any real form has, so that a file whose fields contain each other still ends.
    const DEEPEST: usize = 32;

    let form = document.get_dictionary(form_id(document)?).map_err(text)?;
    let mut found = BTreeMap::new();
    let mut next: Vec<(ObjectId, String, Dictionary, usize)> =
        references(document, form, b"Fields")
            .into_iter()
            .map(|id| (id, String::new(), Dictionary::new(), 0))
            .collect();
    while let Some((id, parent, inherited, depth)) = next.pop() {
        if depth > DEEPEST {
            return Err("the PDF's fields are inside each other".into());
        }
        let own = document.get_dictionary(id).map_err(text)?;
        let mut entries = inherited;
        for key in INHERITED {
            if let Ok(value) = own.get(key) {
                entries.set(*key, value.clone());
            }
        }
        let name = match own.get(b"T").map(|name| resolve(document, name)) {
            Ok(name) => {
                let name = lopdf::decode_text_string(name).map_err(text)?;
                if parent.is_empty() {
                    name
                } else {
                    format!("{parent}.{name}")
                }
            }
            Err(_) => parent,
        };
        let kids = references(document, own, b"Kids");
        let (inner, widgets): (Vec<_>, Vec<_>) = kids.into_iter().partition(|kid| {
            let kid = document.get_dictionary(*kid);
            kid.is_ok_and(|kid| kid.has(b"T"))
        });
        if inner.is_empty() {
            let widgets = if widgets.is_empty() {
                vec![id]
            } else {
                widgets
            };
            let field = RawField {
                id,
                widgets,
                entries,
            };
            if found.insert(name.clone(), field).is_some() {
                return Err(format!("the PDF has two fields called `{name}`"));
            }
        } else {
            next.extend(
                inner
                    .into_iter()
                    .map(|kid| (kid, name.clone(), entries.clone(), depth + 1)),
            );
        }
    }
    Ok(found)
}

/// Marks one box and clears the field's others.
fn check(document: &mut Document, field: &RawField, state: &str) -> Result<(), String> {
    if name_of(&field.entries, b"FT").as_deref() != Some("Btn") {
        return Err("isn't a box to mark".into());
    }
    let mut marked = 0;
    for widget in &field.widgets {
        let has_it = states(document, *widget).iter().any(|name| name == state);
        let shows = if has_it { state } else { "Off" };
        marked += usize::from(has_it);
        let shows = Object::Name(to_name(shows)?);
        dictionary_mut(document, *widget)?.set("AS", shows);
    }
    if marked != 1 {
        return Err(format!("has {marked} boxes called `{state}`"));
    }
    let value = Object::Name(to_name(state)?);
    dictionary_mut(document, field.id)?.set("V", value);
    Ok(())
}

/// The names of a box's marked looks. There is almost always one.
fn states(document: &Document, widget: ObjectId) -> Vec<String> {
    let looks = || {
        let widget = document.get_dictionary(widget).ok()?;
        let looks = resolve(document, widget.get(b"AP").ok()?).as_dict().ok()?;
        resolve(document, looks.get(b"N").ok()?).as_dict().ok()
    };
    let names = looks().into_iter().flat_map(Dictionary::iter);
    names
        .map(|(name, _)| from_latin_1(name))
        .filter(|name| name != "Off")
        .collect()
}

/// Sets a text field, and draws the text everywhere the field shows. Viewers aren't asked to draw
/// it, because printing and previews often don't.
fn write_text(
    document: &mut Document,
    field: &RawField,
    value: &str,
    apart: Option<i64>,
) -> Result<(), String> {
    const MULTILINE: i64 = 1 << 12;
    const COMB: i64 = 1 << 24;

    if name_of(&field.entries, b"FT").as_deref() != Some("Tx") {
        return Err("isn't a text field".into());
    }
    let flags = field.whole(b"Ff").unwrap_or(0);
    // A second line only goes in a field that is made for several.
    let (upper, lower) = match value.split_once('\n') {
        Some((upper, lower)) if flags & MULTILINE != 0 => {
            (to_latin_1(upper)?, Some(to_latin_1(lower)?))
        }
        _ => (to_latin_1(value)?, None),
    };
    let bytes = match &lower {
        Some(lower) => [upper.as_slice(), lower].join(&b'\n'),
        None => upper.clone(),
    };
    let max_length = field.whole(b"MaxLen");
    let length = i64::try_from(bytes.len()).map_err(text)?;
    if max_length.is_some_and(|max| length > max) {
        return Err(format!("`{value}` is too long"));
    }
    let comb = flags & COMB != 0;
    let cells = match apart {
        Some(apart) => Some((Some(apart), 1)),
        None => max_length
            .filter(|cells| comb && *cells > 0)
            .map(|cells| (None, cells)),
    };
    let style = Style::of(document, field)?;
    for widget in &field.widgets {
        let (width, height) = size(document, *widget)?;
        let content = match &lower {
            None => style.draw(&bytes, width, height, cells)?,
            // Each has half of the field.
            Some(lower) => {
                let half = height / 2;
                let mut content = format!("q 1 0 0 1 0 {half} cm\n").into_bytes();
                content.extend(style.draw(&upper, width, half, None)?);
                content.extend(b" Q\n");
                content.extend(style.draw(lower, width, half, None)?);
                content
            }
        };
        let font = Dictionary::from_iter([("F", style.font.clone())]);
        let look = Dictionary::from_iter([
            ("Type", Object::from("XObject")),
            ("Subtype", "Form".into()),
            // Hundredths of a point. Viewers scale this to the size of the field.
            (
                "BBox",
                vec![0.into(), 0.into(), width.into(), height.into()].into(),
            ),
            (
                "Resources",
                Dictionary::from_iter([("Font", Object::from(font))]).into(),
            ),
        ]);
        let look = document.add_object(Stream::new(look, content));
        let looks = Dictionary::from_iter([("N", Object::Reference(look))]);
        dictionary_mut(document, *widget)?.set("AP", looks);
    }
    let value = Object::String(bytes, StringFormat::Literal);
    dictionary_mut(document, field.id)?.set("V", value);
    Ok(())
}

/// How a field's text looks. Every length is in hundredths of a point, so that all of it is exact.
struct Style {
    font: Object,
    /// The width of each character, from `first`, in hundred-thousandths of the font's size.
    widths: Vec<i64>,
    first: i64,
    /// `None` if the form leaves it to whoever fills it in, to fit the field.
    size: Option<i64>,
    /// Everything else in the field's default look, which is its color.
    color: String,
    /// 0 is left, 1 is the middle and 2 is right.
    align: i64,
}

/// The space between a field's edge and its text.
const PADDING: i64 = 200;

/// The largest text for a field that doesn't say how large its text is.
const LARGEST: i64 = 1_000;

/// Text that is too wide is made smaller, but not smaller than this.
const SMALLEST: i64 = 400;

/// How wide Helvetica's characters are, from the space to the last of Latin-1. These are the widths
/// that New York's forms give for Arial.
#[rustfmt::skip]
const HELVETICA: [i64; 224] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278,
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556,
    1015, 667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778,
    667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 278, 278, 278, 469, 556,
    333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556,
    556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584, 350,
    556, 350, 222, 556, 333, 1000, 556, 556, 333, 1000, 667, 333, 1000, 350, 611, 350,
    350, 222, 222, 333, 333, 350, 556, 1000, 333, 1000, 500, 333, 944, 350, 500, 667,
    278, 333, 556, 556, 556, 556, 260, 556, 333, 737, 370, 556, 584, 333, 737, 552,
    400, 549, 333, 333, 333, 576, 537, 278, 333, 333, 365, 556, 834, 834, 834, 611,
    667, 667, 667, 667, 667, 667, 1000, 722, 667, 667, 667, 667, 278, 278, 278, 278,
    722, 722, 778, 778, 778, 778, 778, 584, 778, 722, 722, 722, 722, 667, 667, 611,
    556, 556, 556, 556, 556, 556, 889, 500, 556, 556, 556, 556, 278, 278, 278, 278,
    556, 556, 556, 556, 556, 556, 556, 549, 611, 556, 556, 556, 556, 500, 556, 500,
];

impl Style {
    /// The look that the form's designer chose for the field.
    fn of(document: &Document, field: &RawField) -> Result<Self, String> {
        let form = document.get_dictionary(form_id(document)?).map_err(text)?;
        let look = field.entries.get(b"DA").or_else(|_| form.get(b"DA"));
        let look = look.and_then(Object::as_str).map_err(text)?;
        let look = from_latin_1(look);
        let words: Vec<&str> = look.split_whitespace().collect();
        let at = words.iter().position(|word| *word == "Tf");
        let [font, size, _] = at
            .and_then(|at| words.get(at.checked_sub(2)?..=at))
            .and_then(|found| <[&str; 3]>::try_from(found).ok())
            .ok_or("doesn't say which font to use")?;
        let color = look.replacen(&[font, size, "Tf"].join(" "), "", 1);
        let size = hundredths(size).filter(|size| *size >= 0);
        let size = size.ok_or("doesn't say how large its text is")?;
        // In a PDF, 0 means any size that fits.
        let size = Some(size).filter(|size| *size > 0);

        let fonts = form.get(b"DR").and_then(|all| {
            let all = resolve(document, all).as_dict()?;
            resolve(document, all.get(b"Font")?).as_dict()
        });
        let name = font.trim_start_matches('/');
        let fonts = fonts.map_err(|_| "the form doesn't have any fonts")?;
        let font = fonts.get(name.as_bytes());
        let font = font.map_err(|_| format!("the form doesn't have the font `{name}`"))?;
        let about = resolve(document, font).as_dict().map_err(text)?;
        // Every viewer has Helvetica, so a PDF can leave out its widths. Arial has the same ones.
        let is_helvetica = name_of(about, b"BaseFont").as_deref() == Some("Helvetica");
        let arial = (is_helvetica && !about.has(b"Widths"))
            .then(|| fonts.get(b"Arial").ok())
            .flatten();
        let (font, about) = match arial {
            Some(arial) => (arial, resolve(document, arial).as_dict().map_err(text)?),
            None => (font, about),
        };
        if is_helvetica && !about.has(b"Widths") {
            return Ok(Self {
                font: font.clone(),
                widths: HELVETICA.iter().map(|width| width * 100).collect(),
                first: 32,
                size,
                color,
                align: field.whole(b"Q").unwrap_or(0),
            });
        }
        let widths = about.get(b"Widths").map(|widths| resolve(document, widths));
        let widths = widths
            .and_then(Object::as_array)
            .map_err(|_| format!("the font `{name}` doesn't give its widths"))?;
        Ok(Self {
            font: font.clone(),
            widths: (widths.iter())
                .map(|width| points(resolve(document, width)))
                .collect::<Option<_>>()
                .ok_or("the font's widths aren't numbers")?,
            first: about
                .get(b"FirstChar")
                .and_then(Object::as_i64)
                .unwrap_or(0),
            size,
            color,
            align: field.whole(b"Q").unwrap_or(0),
        })
    }

    /// The size for text that has to fit in a field.
    fn fitted(&self, bytes: &[u8], width: i64, height: i64) -> Result<i64, String> {
        let largest = self.size.unwrap_or(LARGEST.min(height * 8 / 10));
        let room = (width - 2 * PADDING).max(0);
        // How wide the text is at a size of 1,000 points.
        let wide = self.width(bytes, 100_000)?.max(1);
        Ok(largest.min((room * 100_000 / wide).max(SMALLEST)))
    }

    fn width(&self, bytes: &[u8], size: i64) -> Result<i64, String> {
        let mut total = 0;
        for byte in bytes {
            let at = usize::try_from(i64::from(*byte) - self.first).ok();
            let width = at.and_then(|at| self.widths.get(at));
            total += width.ok_or("the font doesn't have one of the characters")?;
        }
        Ok(total * size / 100_000)
    }

    /// The drawing commands. `cells` gives each character its own place: so many of them share this
    /// width, or the whole field.
    fn draw(
        &self,
        bytes: &[u8],
        width: i64,
        height: i64,
        cells: Option<(Option<i64>, i64)>,
    ) -> Result<Vec<u8>, String> {
        let size = match (cells, self.size) {
            (Some(_), Some(size)) => size,
            _ => self.fitted(bytes, width, height)?,
        };
        // Capitals and digits are about seven tenths of a font's size.
        let baseline = (height - size * 7 / 10) / 2;
        let mut places = Vec::new();
        if let Some((across, cells)) = cells {
            let across = across.unwrap_or(width);
            for (cell, byte) in (0_i64..).zip(bytes) {
                let middle = across * (2 * cell + 1) / (2 * cells);
                let letter = std::slice::from_ref(byte);
                places.push((middle - self.width(letter, size)? / 2, letter));
            }
        } else {
            let room = width - 2 * PADDING - self.width(bytes, size)?;
            if room < 0 {
                return Err(format!("`{}` doesn't fit", from_latin_1(bytes)));
            }
            let from = match self.align {
                1 => room / 2,
                2 => room,
                _ => 0,
            };
            places.push((PADDING + from, bytes));
        }
        let color = self.color.trim();
        let mut content = format!("q BT {color} /F {size} Tf\n").into_bytes();
        for (x, bytes) in places {
            content.extend(format!("1 0 0 1 {x} {baseline} Tm <").bytes());
            content.extend(
                bytes
                    .iter()
                    .flat_map(|byte| format!("{byte:02x}").into_bytes()),
            );
            content.extend(b"> Tj\n");
        }
        content.extend(b"ET Q");
        Ok(content)
    }
}

/// Writes on a page where there is no field.
fn write_at(
    document: &mut Document,
    page: usize,
    (x, y): (i64, i64),
    words: &str,
) -> Result<(), String> {
    let hex = hex(words)?;
    if page == document.page_iter().count() + 1 {
        add_blank_page(document)?;
    }
    let page = document.page_iter().nth(page.saturating_sub(1));
    let page = page.ok_or("the PDF has no such page")?;
    let font = helvetica(document, "Helvetica");
    let fonts = Dictionary::from_iter([("HenryTaxText", Object::Reference(font))]);
    let after = format!("Q q BT 0 0 0.5 rg /HenryTaxText 8 Tf 1 0 0 1 {x} {y} Tm <{hex}> Tj ET Q");
    draw_over(document, page, after, b"Font", &fonts)
}

/// Adds an empty page at the end, for a form that asks for a separate sheet.
fn add_blank_page(document: &mut Document) -> Result<(), String> {
    let tree = document
        .catalog()
        .and_then(|catalog| catalog.get(b"Pages")?.as_reference());
    let tree = tree.map_err(text)?;
    let size = [0, 0, 612, 792].map(Object::Integer).to_vec();
    let page = document.add_object(Dictionary::from_iter([
        ("Type", Object::from("Page")),
        ("Parent", Object::Reference(tree)),
        ("MediaBox", Object::Array(size)),
        ("Resources", Object::Dictionary(Dictionary::new())),
    ]));
    append(document, tree, "Kids", &[page])?;
    let count = i64::try_from(document.get_pages().len()).map_err(text)?;
    dictionary_mut(document, tree)?.set("Count", count);
    Ok(())
}

fn hex(words: &str) -> Result<String, String> {
    let bytes = to_latin_1(words)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// One of the fonts that every PDF viewer has.
fn helvetica(document: &mut Document, name: &str) -> ObjectId {
    document.add_object(Dictionary::from_iter([
        ("Type", Object::from("Font")),
        ("Subtype", "Type1".into()),
        ("BaseFont", name.into()),
        ("Encoding", "WinAnsiEncoding".into()),
    ]))
}

/// Writes large outlined words up the page, and again along its bottom edge.
fn stamp_pages(document: &mut Document, words: &str) -> Result<(), String> {
    let hex = hex(words)?;
    let font = helvetica(document, "Helvetica-Bold");
    let after = format!(
        "Q q BT 1 Tr 1 w 0.8 0.3 0.3 RG /HenryTaxStamp 64 Tf 0.6 0.8 -0.8 0.6 150 170 Tm <{hex}> Tj\n\
         0 Tr 0.8 0 0 rg /HenryTaxStamp 11 Tf 1 0 0 1 250 8 Tm <{hex}> Tj ET Q"
    );
    let fonts = Dictionary::from_iter([("HenryTaxStamp", Object::Reference(font))]);
    let pages: Vec<ObjectId> = document.page_iter().collect();
    for page in pages {
        draw_over(document, page, after.clone(), b"Font", &fonts)?;
    }
    Ok(())
}

/// Draws on top of a page. `after` must start with `Q`, because a page may leave the drawing state
/// changed, so ours goes outside a saved one. It can use these resources of one kind.
fn draw_over(
    document: &mut Document,
    page: ObjectId,
    after: String,
    kind: &[u8],
    needs: &Dictionary,
) -> Result<(), String> {
    let before = document.add_object(Stream::new(Dictionary::new(), b"q".to_vec()));
    let after = document.add_object(Stream::new(Dictionary::new(), after.into_bytes()));
    let resources = inherited(document, page, b"Resources");
    let resources = resources.as_ref().and_then(|found| found.as_dict().ok());
    let mut resources = resources.cloned().unwrap_or_default();
    let known = resources.get(kind);
    let known = known.and_then(|known| resolve(document, known).as_dict());
    let mut known = known.cloned().unwrap_or_default();
    // `extend` would make a list of two that have the same name, such as our font for a second line.
    for (name, need) in needs {
        known.set(name.clone(), need.clone());
    }
    resources.set(kind, known);

    let mut contents = vec![Object::Reference(before)];
    contents.extend(
        document
            .get_page_contents(page)
            .into_iter()
            .map(Object::Reference),
    );
    contents.push(Object::Reference(after));
    let page = dictionary_mut(document, page)?;
    page.set("Resources", resources);
    page.set("Contents", contents);
    Ok(())
}

/// A page's own value under this key, or the one it inherits.
fn inherited(document: &Document, page: ObjectId, key: &[u8]) -> Option<Object> {
    const DEEPEST: usize = 32;
    let mut at = document.get_dictionary(page).ok()?;
    for _ in 0..DEEPEST {
        if let Ok(found) = at.get(key) {
            return Some(resolve(document, found).clone());
        }
        at = resolve(document, at.get(b"Parent").ok()?).as_dict().ok()?;
    }
    None
}

fn form_id(document: &Document) -> Result<ObjectId, String> {
    let form = document
        .catalog()
        .and_then(|catalog| catalog.get(b"AcroForm")?.as_reference());
    form.map_err(|_| "the PDF has no form to fill in".into())
}

/// The width and height of a widget, in hundredths of a point.
fn size(document: &Document, widget: ObjectId) -> Result<(i64, i64), String> {
    let [left, bottom, right, top] = corners(document, widget, b"Rect")?;
    Ok((right - left, top - bottom))
}

/// The left, bottom, right and top of a rectangle, in hundredths of a point.
fn corners(document: &Document, holder: ObjectId, key: &[u8]) -> Result<[i64; 4], String> {
    let holder = match document.get_object(holder).map_err(text)? {
        Object::Stream(stream) => &stream.dict,
        other => other.as_dict().map_err(text)?,
    };
    let corners = holder.get(key).map(|corners| resolve(document, corners));
    let corners = corners.and_then(Object::as_array).map_err(text)?;
    let corners: Option<Vec<i64>> = corners.iter().map(points).collect();
    match corners.as_deref() {
        // Either corner can come first.
        Some(&[x1, y1, x2, y2]) if x1 != x2 && y1 != y2 => {
            Ok([x1.min(x2), y1.min(y2), x1.max(x2), y1.max(y2)])
        }
        _ => Err("has no size".into()),
    }
}

/// A number from the PDF, in hundredths.
fn points(number: &Object) -> Option<i64> {
    match number {
        Object::Integer(whole) => whole.checked_mul(100),
        Object::Real(real) => hundredths(&real.to_string()),
        _ => None,
    }
}

/// Reads a decimal number exactly, leaving out anything smaller than a hundredth.
fn hundredths(number: &str) -> Option<i64> {
    let (sign, number) = match number.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, number),
    };
    let (whole, part) = number.split_once('.').unwrap_or((number, ""));
    let digits = |text: &str| text.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(whole) || !digits(part) || (whole.is_empty() && part.is_empty()) {
        return None;
    }
    let part: String = part.chars().chain("00".chars()).take(2).collect();
    let number: i64 = format!("0{whole}{part}").parse().ok()?;
    Some(sign * number)
}

/// Text for a field. For these characters, the encodings of the field and of its font agree.
pub fn to_latin_1(text: &str) -> Result<Vec<u8>, String> {
    let byte = |letter: char| match letter {
        ' '..='~' | '\u{a1}'..='\u{ac}' | '\u{ae}'..='\u{ff}' => u8::try_from(letter).ok(),
        _ => None,
    };
    text.chars()
        .map(|letter| byte(letter).ok_or_else(|| format!("can't write `{letter}`")))
        .collect()
}

/// The name of a box, which can be any bytes. New York's have some from an old encoding.
fn to_name(name: &str) -> Result<Vec<u8>, String> {
    let bytes = name.chars().map(u8::try_from).collect::<Result<_, _>>();
    bytes.map_err(|_| format!("`{name}` can't be a box's name"))
}

fn from_latin_1(bytes: &[u8]) -> String {
    bytes.iter().copied().map(char::from).collect()
}

/// Follows a reference to what it stands for.
fn resolve<'a>(document: &'a Document, object: &'a Object) -> &'a Object {
    let found = document.dereference(object);
    found.map_or(&Object::Null, |(_, object)| object)
}

/// The references in an array.
fn references(document: &Document, dictionary: &Dictionary, key: &[u8]) -> Vec<ObjectId> {
    let list = dictionary.get(key).map(|list| resolve(document, list));
    let list = list.and_then(Object::as_array).map(Vec::as_slice);
    let list = list.unwrap_or_default().iter();
    list.filter_map(|object| object.as_reference().ok())
        .collect()
}

fn name_of(dictionary: &Dictionary, key: &[u8]) -> Option<String> {
    let name = dictionary.get(key).and_then(Object::as_name).ok()?;
    Some(from_latin_1(name))
}

fn dictionary_mut(document: &mut Document, id: ObjectId) -> Result<&mut Dictionary, String> {
    document.get_dictionary_mut(id).map_err(text)
}

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

#[cfg(test)]
mod tests;
