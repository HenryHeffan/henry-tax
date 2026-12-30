//! Places facts on official PDF forms. Never calculates.
//!
//! Each form and year has a map and the agency's own PDF in `forms-src/`. The maps are part of the
//! library. The PDFs aren't, because they are large: the caller passes one in, and its hash proves
//! that it is the file the map was written for.

#[cfg(test)]
mod check;
mod map;
mod pdf;

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::engine::{FactKey, FactRef, Subject};
pub use map::{ByHand, Filer, FormMap, Placed};
#[cfg(test)]
pub use pdf::{Put, fields, title};

/// Where each PDF came from.
const SOURCES: &str = include_str!("../../forms-src/sources.json");

macro_rules! maps {
    ($($path:literal)+) => {
        &[$(($path, include_str!(concat!("../../forms-src/", $path, ".map.json")))),+]
    };
}

const MAPS: &[(&str, &str)] = maps! {
    "us/2023/f1040"
    "us/2024/f1040"
    "us/2025/f1040"
    "ny/2023/it201"
    "ny/2024/it201"
    "ny/2025/it201"
};

/// One form for one year.
#[derive(Clone, Debug)]
pub struct Form {
    /// Such as `us/2025/f1040`. The PDF and the map are at this path in `forms-src/`.
    pub path: &'static str,
    /// The SHA-256 hash of the PDF.
    pub sha256: String,
    map: FormMap,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PdfSource {
    path: String,
    /// The official address it was downloaded from.
    #[allow(dead_code, reason = "a record for people")]
    source: String,
    sha256: String,
}

/// Every form for a year, in the order they are filed.
pub fn for_year(year: u16) -> Result<Vec<Form>, String> {
    let sources: Vec<PdfSource> =
        serde_json::from_str(SOURCES).map_err(|error| format!("sources.json: {error}"))?;
    let this_year = format!("/{year}/");
    let maps = MAPS.iter().filter(|(path, _)| path.contains(&this_year));
    maps.map(|(path, text)| {
        let source = sources.iter().find(|source| source.path == *path);
        Ok(Form {
            path,
            sha256: source
                .ok_or_else(|| format!("sources.json doesn't have {path}"))?
                .sha256
                .clone(),
            map: FormMap::read(text).map_err(|error| format!("{path}: {error}"))?,
        })
    })
    .collect()
}

impl Form {
    /// The form's own short name, such as `f1040`.
    pub fn name(&self) -> &'static str {
        self.path.rsplit('/').next().unwrap_or(self.path)
    }

    pub fn title(&self) -> &str {
        &self.map.title
    }

    /// What the user must fill in.
    pub fn by_hand(&self) -> &[ByHand] {
        &self.map.by_hand
    }

    /// Everything the form shows about a return. `results` are how the returns end. The form isn't
    /// finished until those that belong to its agency are known, even if it doesn't show them.
    pub fn place(&self, filer: &Filer, results: &[FactKey]) -> Placed {
        let mut placed = self.map.place(filer);
        let own = |fact: &&FactKey| self.path.split('/').next() == Some(fact.namespace());
        for result in results.iter().filter(own) {
            let subject = Subject::Return(filer.tax_return.id.clone());
            let info = filer.ruleset.fact(*result);
            let fact = info.and_then(|info| FactRef::about(info, subject));
            if let Some(Err(blocked)) = fact.map(|fact| filer.evaluation.result(&fact)) {
                placed.block(blocked);
            }
        }
        placed
    }

    /// The filled PDF. A final one is refused unless everything on it is known. A draft leaves out
    /// what isn't, and says that it is a draft on every page.
    pub fn fill(&self, blank: &[u8], placed: &Placed, draft: bool) -> Result<Vec<u8>, String> {
        let hash: String = Sha256::digest(blank)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        if hash != self.sha256 {
            return Err(format!(
                "this isn't the official {} for the year",
                self.title()
            ));
        }
        if placed.needed == Some(false) {
            return Err(format!("this return doesn't need {}", self.title()));
        }
        if !draft && !placed.is_ready() {
            return Err(format!(
                "{} can only be a draft while something is missing or unsupported",
                self.title()
            ));
        }
        pdf::fill(blank, &placed.values, draft.then_some("Draft, do not file"))
    }
}

impl Placed {
    /// Whether a final PDF can be made.
    pub fn is_ready(&self) -> bool {
        self.needed.is_some() && self.blocked.is_none() && self.problems.is_empty()
    }
}
