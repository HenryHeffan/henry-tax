//! How to print, sign and mail a return: the instructions of each agency, by year.

use serde::Deserialize;

/// The instructions for one agency and year.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Filing {
    /// The official instructions that the steps come from.
    pub source: Link,
    pub steps: Vec<Step>,
    pub addresses: Vec<Address>,
    pub address_cite: String,
    /// Where to look for an address that isn't here.
    pub check: Link,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub title: String,
    pub what: String,
    /// The official source.
    pub cite: String,
    /// Only for a return that has something in this list, such as `w2s`, or that has a form with an
    /// amount in this box, such as `facts.interest_forms.state_withheld`, or someone for whom this is so,
    /// such as `us.dependent.claimed_by_release`.
    pub with: Option<String>,
    /// Only for a return with tax to pay.
    #[serde(default)]
    pub owed: bool,
    pub link: Option<Link>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub what: String,
    pub url: String,
}

/// Where to mail a return. An address is missing if official sources disagree about it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Address {
    /// For people who live in one of these states. Empty if it is for everyone.
    pub states: Vec<String>,
    pub with_payment: Option<Vec<String>>,
    pub without_payment: Option<Vec<String>>,
}

macro_rules! filings {
    ($($path:literal)+) => {
        &[$(($path, include_str!(concat!("../../forms-src/", $path, "/filing.json")))),+]
    };
}

const FILINGS: &[(&str, &str)] = filings! {
    "us/2023" "us/2024" "us/2025"
    "ny/2023" "ny/2024" "ny/2025"
    "ma/2023" "ma/2024" "ma/2025"
};

/// The instructions for this agency and year.
pub fn filing(agency: &str, year: u16) -> Result<Filing, String> {
    let path = format!("{agency}/{year}");
    let found = FILINGS.iter().find(|(known, _)| *known == path);
    let (_, text) = found.ok_or_else(|| format!("there are no instructions for {path}"))?;
    serde_json::from_str(text).map_err(|error| format!("{path}/filing.json: {error}"))
}
