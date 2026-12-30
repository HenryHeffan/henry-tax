//! A form map: which fact goes in which field of one form for one year.
//!
//! It can format, split and repeat values, and mark a box for one answer. It can't calculate, so a
//! line that needs a value no fact holds is listed under `by_hand` until there is one.
//!
//! A form that we can't fill in yet has a map with no lines and no PDF. It is there so that a return
//! that needs it can say so.

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FormMap {
    /// What the form is called, such as "Form 1040".
    pub title: String,
    /// The yes or no fact that says whether the return needs this form. Without one, it always does.
    pub needed_if: Option<String>,
    pub lines: Vec<Line>,
    /// Facts about the return that this form doesn't show.
    #[serde(default)]
    pub unplaced: Vec<Unplaced>,
    /// What the user must fill in.
    #[serde(default)]
    pub by_hand: Vec<ByHand>,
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
}

/// Names of fields in the PDF.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum Place {
    One(String),
    /// For a fact about the items of a list: the field in each row, from the top.
    Rows(Vec<String>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    /// Whole dollars, without commas. Refuses cents and negative amounts.
    Dollars,
    Text,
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

    /// The facts it shows, and the one it tests to see whether the form is needed.
    #[cfg(feature = "lint")]
    pub fn facts(self) -> impl Iterator<Item = String> {
        let shown = self.lines.into_iter().map(|line| line.fact);
        shown.chain(self.needed_if)
    }
}
