//! A form map: which fact goes in which field of one form for one year.
//!
//! It can format, split and repeat values, and mark a box for one answer. It can't calculate, so a
//! line that needs a value no fact holds is listed under `by_hand` until there is one.
//!
//! A form that we can't fill in yet has a map with no lines and no PDF. It is there so that a return
//! that needs it can say so.
//!
//! A form can also have records, each a copy of one item in a list, such as a W-2. When there are more
//! items than one copy of the form has records, there are more copies.

use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FormMap {
    /// What the form is called, such as "Form 1040".
    pub title: String,
    /// The yes or no fact that says whether the return needs this form. Without one, it always does.
    pub needed_if: Option<String>,
    pub lines: Vec<Line>,
    pub records: Option<Records>,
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
    /// The list, such as `w2s`.
    pub list: String,
    /// Only an item with a row like this gets a record.
    pub having: Option<Having>,
    /// How many records one copy of the form has.
    pub per_copy: usize,
    /// Facts about an item, and about the rows in it.
    pub lines: Vec<Line>,
    /// Facts about an item that a record doesn't show.
    #[serde(default)]
    pub unplaced: Vec<Unplaced>,
    /// What the user must fill in on each record. `{whose}` stands for the person whose it is.
    pub by_hand: String,
}

/// A row that an item must have: one with the right code, and with something in this amount.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Having {
    pub row: Pick,
    /// The name of a fact about the same row.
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
    /// Leave the line blank if this other fact about the return is zero or no.
    pub blank_unless: Option<String>,
    /// For a box to mark: the answer it is for. Any other answer leaves it alone.
    pub when: Option<Answer>,
    /// For a box to mark: its name in the PDF, because one field can have several boxes.
    #[serde(rename = "box")]
    pub mark: Option<String>,
    /// For a code: what the form calls each one. Without this, it is written as it is.
    pub words: Option<BTreeMap<String, String>>,
    /// The most characters the field takes, if a value could have more.
    pub longest: Option<usize>,
    /// For the rows in a record: only these.
    pub only: Option<Pick>,
    /// For the rows in a record: all but these.
    pub except: Option<Pick>,
    /// For the rows in a record: the ones that don't fit go on in another record.
    #[serde(default)]
    pub goes_on: bool,
    /// For a record: write it again on each record that the item goes on in.
    #[serde(default)]
    pub again: bool,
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    /// Whole dollars, without commas. Refuses cents and negative amounts.
    Dollars,
    /// Text, a code, or how many there are of something.
    Text,
    /// The digits of a number that is written with hyphens.
    Digits,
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
}

impl FormMap {
    pub fn read(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|error| error.to_string())
    }

    /// Whether it says how to fill in a PDF.
    #[cfg(feature = "pdf")]
    pub fn has_lines(&self) -> bool {
        !self.lines.is_empty() || self.records.is_some()
    }

    /// The facts it shows, and the one it tests to see whether the form is needed.
    #[cfg(feature = "lint")]
    pub fn facts(self) -> impl Iterator<Item = String> {
        let records = self.records.into_iter();
        let in_records = records.flat_map(|records| {
            let picks = records
                .lines
                .iter()
                .flat_map(|line| [&line.only, &line.except]);
            let having = records.having.iter();
            let (rows, amounts): (Vec<_>, Vec<_>) = having
                .map(|having| (&having.row, having.amount.clone()))
                .unzip();
            let picks = picks.flatten().chain(rows);
            let picks: Vec<_> = picks.map(|pick| pick.fact.clone()).collect();
            let shown = records.lines.into_iter().map(|line| line.fact);
            shown.chain(picks).chain(amounts)
        });
        let shown = self.lines.into_iter().map(|line| line.fact);
        shown.chain(in_records).chain(self.needed_if)
    }
}
