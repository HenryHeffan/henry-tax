//! A form map: which fact goes in which field of one form for one year.
//!
//! It can format, split and repeat values, and mark a box for one answer. It can't calculate, so a
//! line that needs a value no fact holds is listed under `by_hand` until there is one.
//!
//! A form that we can't fill in yet has a map with no lines and no PDF. It is there so that a return
//! that needs it can say so.
//!
//! A form can also have records, each a copy of one item in a list, such as a W-2. When there are more
//! items than one copy of the form has records, there are more copies. Several lists can share a
//! form's records, such as every kind of 1099: each goes on where the one before it stopped.

use std::collections::BTreeMap;

use crate::engine::Scope;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FormMap {
    /// What the form is called, such as "Form 1040".
    pub title: String,
    /// The yes or no fact that says whether the return needs this form. Without one, it always does.
    pub needed_if: Option<String>,
    pub lines: Vec<Line>,
    /// The lists that have records, in order. Each fills the same places on the form.
    #[serde(default)]
    pub records: Vec<Records>,
    /// Facts about the return that this form doesn't show.
    #[serde(default)]
    pub unplaced: Vec<Unplaced>,
    /// What the user must fill in.
    #[serde(default)]
    pub by_hand: Vec<ByHand>,
}

/// The part of a form that repeats for each item of a list.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Records {
    /// The list, such as `w2s`, or `people` for everyone on the return.
    pub list: String,
    /// Only when the answer to this question about the return is yes. Otherwise nobody has been asked
    /// about the list.
    pub only_if: Option<String>,
    /// Only an item with this gets a record.
    pub having: Option<Having>,
    /// How many records one copy of the form has.
    pub per_copy: usize,
    /// Start with the latest of these dates, such as the youngest child.
    pub latest_first: Option<String>,
    /// Start at the first record, whatever the lists before it took, because it has places of its own.
    #[serde(default)]
    pub own_records: bool,
    /// Only fill in one copy. The user adds the rest, as `by_hand` says.
    #[serde(default)]
    pub rest_by_hand: bool,
    /// Only fill in one copy, because the form says that it needs no more than that.
    #[serde(default)]
    pub rest_not_needed: bool,
    /// Facts about an item, and about the rows in it.
    pub lines: Vec<Line>,
    /// Facts about an item that a record doesn't show.
    #[serde(default)]
    pub unplaced: Vec<Unplaced>,
}

/// What an item must have: something in this amount, on a row with the right code if it is on a row,
/// or a yes to this about the item.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Having {
    pub row: Option<Pick>,
    /// The name of a fact about the same row, or about the item if there is no `row`.
    pub amount: String,
}

/// Picks the rows whose code is one of these.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pick {
    pub fact: String,
    pub codes: Vec<String>,
}

/// One fact, and where it goes.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    /// The line's label on the form.
    pub label: String,
    pub fact: String,
    /// For a fact about a person: 1 is the first on the return, and 2 is their spouse.
    pub person: Option<usize>,
    pub field: Place,
    pub format: Format,
    /// For dollars: leave the line blank instead of writing 0.
    #[serde(default)]
    pub blank_if_zero: bool,
    /// For dollars: how to write a loss. Without this, a negative amount is a mistake.
    pub loss: Option<Loss>,
    /// With `blank_if_zero`: write the 0 after all if this other fact about the return isn't zero
    /// or no.
    pub but_zero_beside: Option<String>,
    /// Leave the line blank if this other fact about the return is zero, no or not known. If it isn't
    /// optional, the form waits until that is known.
    pub blank_unless: Option<String>,
    /// With `blank_unless`: leave it blank unless this other fact isn't zero either.
    pub and_unless: Option<String>,
    /// For a box to mark: the answer it is for. Any other answer leaves it alone. An optional box
    /// without this is marked for every answer.
    pub when: Option<Answer>,
    /// For a box to mark: its name in the PDF, because one field can have several boxes.
    #[serde(rename = "box")]
    pub mark: Option<String>,
    /// For text: write this before it, such as a decimal point that the paper doesn't have.
    pub before: Option<String>,
    /// For a code: what the form calls each one. Without this, it is written as it is. For digits: a
    /// word, in small letters, that can be there instead, and what the form calls it.
    pub words: Option<BTreeMap<String, String>>,
    /// The most characters the field takes, if a value could have more.
    pub longest: Option<usize>,
    /// With `longest`: say what to write by hand if a value has more, such as a long address. What is
    /// optional always does.
    #[serde(default)]
    pub by_hand_if_long: bool,
    /// For digits: how many there must be.
    pub exactly: Option<usize>,
    /// For digits in a box that the paper divides, such as 3, 2 and 4 for a Social Security number:
    /// how far apart they are, in hundredths of a point. Without this, the PDF decides.
    pub spacing: Option<i64>,
    /// For a detail that no result depends on, such as a name. The form can be made without it, and
    /// then says that the field is blank.
    #[serde(default)]
    pub optional: bool,
    /// For an optional detail that some people don't have, such as an apartment number.
    #[serde(default)]
    pub may_be_blank: bool,
    /// Write this instead of the value, which only has to be known. For a yes or no, only for a yes.
    pub says: Option<String>,
    /// For text: another fact about the same thing, which goes after it if there is one.
    pub and: Option<String>,
    /// For text: only this character of it, counting from 1, because each has its own field.
    pub character: Option<usize>,
    /// With `character`: this many from there on, when a number has a field for each part.
    pub characters: Option<usize>,
    /// With `and`: it is the last name after a first name, so no comma, and nobody lacks one.
    #[serde(default)]
    pub full_name: bool,
    /// With `and`: it goes on a second line. Only for a field that is tall enough.
    #[serde(default)]
    pub below: bool,
    /// For `amounts`: what each one is called on the form. The line's own fact isn't among them.
    #[serde(default)]
    pub parts: Vec<Part>,
    /// For a record: the fact is about the person that the item belongs to.
    #[serde(default)]
    pub whose: bool,
    /// Write it on every copy of the form, not only the first.
    #[serde(default)]
    pub each_copy: bool,
    /// For the rows in a record: only these. For any other line: only if this other fact, about the
    /// return or the same person, is one of these.
    pub only: Option<Pick>,
    /// For the rows in a record: all but these.
    pub except: Option<Pick>,
    /// For the rows in a record: the ones that don't fit go on in another record.
    #[serde(default)]
    pub goes_on: bool,
    /// For a record: write it again on each record that the item goes on in.
    #[serde(default)]
    pub again: bool,
    /// For the rows in a record: only one of them, because the form says that it needs no more. The
    /// first with something in this other fact about the row, or the first if none has.
    pub only_one_with: Option<String>,
    /// For a record: only on the first copy of the form, for a total that one copy has.
    #[serde(default)]
    pub first_copy: bool,
}

/// Names of fields in the PDF.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum Place {
    One(String),
    /// For a fact about the items of a list: the field in each row, from the top.
    /// In a record, the field in each of a copy's records.
    Rows(Vec<String>),
    /// For a fact about the rows in an item: the fields in each of a copy's records.
    RowsInRecords(Vec<Vec<String>>),
    /// A place on the page that has no field, in points from its bottom left corner.
    Spot {
        page: usize,
        x: i64,
        y: i64,
    },
}

/// One of several amounts on the same line.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub fact: String,
    pub name: String,
}

/// How a form wants a loss written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Loss {
    /// As (1,000).
    Parentheses,
    /// The parentheses are already on the paper.
    PrintedParentheses,
    /// As -1,000.
    Minus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    /// The first five digits of a ZIP code.
    Zip5,
    /// Whole dollars, without commas. Refuses cents, and a loss unless `loss` says how to write it.
    Dollars,
    /// Text, a code, a decimal, or how many there are of something.
    Text,
    /// The first three decimals of a rate, with zeros at the end, for a line whose point is printed.
    Decimals,
    /// The digits of a number that is written with hyphens.
    Digits,
    /// A Social Security number, with its hyphens.
    Ssn,
    /// The city in "City, ST 12345".
    City,
    /// The two letters of the state in it.
    StateInAddress,
    /// The ZIP code in it.
    ZipInAddress,
    /// A first name, and the person's middle initial after it.
    FirstAndMiddle,
    /// For a last name: the full name of everyone on the return.
    Names,
    /// The first three digits of a phone number.
    AreaCode,
    /// The rest of a phone number.
    PhoneAfterAreaCode,
    /// The name and amount of each of the `parts` that isn't zero.
    Amounts,
    /// A 0 for a no. For a line that must have one when something doesn't apply.
    ZeroIfNo,
    /// A date, as `mmddyyyy`.
    Date,
    /// A mark in a box.
    Check,
}

/// A yes or no, or a code.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Answer {
    YesNo(bool),
    Code(String),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unplaced {
    pub fact: String,
    #[allow(dead_code, reason = "a note for people")]
    pub why: String,
    /// The form would be wrong without it if it were anything but zero or no.
    #[serde(default)]
    pub must_be_zero: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ByHand {
    pub label: String,
    /// What belongs there, for the user.
    pub what: String,
    /// Only if there are more records than this.
    pub if_records_over: Option<usize>,
    /// With that: only count the records of this list. Without it, the list with the most counts.
    pub list: Option<String>,
}

/// The name of the list that this scope is for. Dependents are a list too.
pub fn list_name(scope: Scope) -> Option<&'static str> {
    match scope {
        Scope::Item(key) => Some(key.as_str()),
        Scope::Dependent => Some("dependents"),
        Scope::Person => Some("people"),
        _ => None,
    }
}

impl FormMap {
    pub fn read(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|error| error.to_string())
    }

    /// Whether it says how to fill in a PDF.
    #[cfg(feature = "pdf")]
    pub fn has_lines(&self) -> bool {
        !self.lines.is_empty() || !self.records.is_empty()
    }

    /// The facts it shows, the ones that stop it unless they are zero, and the one that says whether
    /// it is needed.
    #[cfg(feature = "lint")]
    pub fn facts(self) -> impl Iterator<Item = String> {
        let records = self.records.into_iter();
        let in_records = records.flat_map(|records| {
            let refused = refused(&records.unplaced);
            let picks = records
                .lines
                .iter()
                .flat_map(|line| [&line.only, &line.except]);
            let having = records.having.iter();
            let (rows, amounts): (Vec<_>, Vec<_>) = having
                .map(|having| (having.row.iter(), having.amount.clone()))
                .unzip();
            let picks = picks.flatten().chain(rows.into_iter().flatten());
            let picks: Vec<_> = picks.map(|pick| pick.fact.clone()).collect();
            let shown = records.lines.into_iter().flat_map(Line::facts);
            shown.chain(picks).chain(amounts).chain(refused)
        });
        let shown = self.lines.into_iter().flat_map(Line::facts);
        shown.chain(in_records).chain(self.needed_if)
    }
}

/// The facts that a form refuses to leave out quietly.
#[cfg(feature = "lint")]
fn refused(unplaced: &[Unplaced]) -> Vec<String> {
    let refused = unplaced.iter().filter(|unplaced| unplaced.must_be_zero);
    refused.map(|unplaced| unplaced.fact.clone()).collect()
}

#[cfg(feature = "lint")]
impl Line {
    fn facts(self) -> impl Iterator<Item = String> {
        let parts = self.parts.into_iter().map(|part| part.fact);
        let only = self.only.map(|only| only.fact);
        let others = only
            .into_iter()
            .chain(self.blank_unless)
            .chain(self.but_zero_beside)
            .chain(self.and);
        parts.chain(others).chain([self.fact])
    }
}
