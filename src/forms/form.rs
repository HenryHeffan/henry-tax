//! Official forms: which there are for a year, and filling them in.

use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::map::FormMap;
use super::place::{Filer, Placed};
use super::{MAPS, pdf};
use crate::engine::{FactKey, FactRef, Subject};

/// Where each PDF came from.
const SOURCES: &str = include_str!("../../forms-src/sources.json");

/// What every page of a draft says.
const DRAFT: &str = "Draft, do not file";

/// One form for one year.
#[derive(Clone, Debug)]
pub struct Form {
    /// Such as `us/2025/f1040`. The PDF and the map are at this path in `forms-src/`.
    pub path: &'static str,
    /// The SHA-256 hash of the PDF. `None` if we can't fill in this form yet.
    pub sha256: Option<String>,
    pub(super) map: FormMap,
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
        let map = FormMap::read(text).map_err(|error| format!("{path}: {error}"))?;
        let source = sources.iter().find(|source| source.path == *path);
        if source.is_none() && map.has_lines() {
            return Err(format!("sources.json doesn't have {path}"));
        }
        Ok(Form {
            path,
            sha256: source.map(|source| source.sha256.clone()),
            map,
        })
    })
    .collect()
}

impl Form {
    /// The form's own short name, such as `f1040`.
    pub fn name(&self) -> &'static str {
        self.path.rsplit('/').next().unwrap_or(self.path)
    }

    /// The namespace of the tax it is for, such as `us`.
    pub fn agency(&self) -> &'static str {
        self.path.split('/').next().unwrap_or(self.path)
    }

    pub fn title(&self) -> &str {
        &self.map.title
    }

    /// Everything the form shows about a return. `results` are how the returns end. The form isn't
    /// finished until those that belong to its agency are known, even if it doesn't show them.
    pub fn place(&self, filer: &Filer, results: &[FactKey]) -> Placed {
        let mut placed = self.map.place(filer);
        if placed.needed == Some(false) {
            return placed;
        }
        let own = |fact: &&FactKey| self.agency() == fact.namespace();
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

    /// Whether a final PDF can be made.
    pub fn is_ready(&self, placed: &Placed) -> bool {
        self.sha256.is_some() && placed.is_ready()
    }

    /// The filled PDF. A final one is refused unless everything on it is known. A draft leaves out
    /// what isn't, and says that it is a draft on every page.
    pub fn fill(&self, blank: &[u8], placed: &Placed, draft: bool) -> Result<Vec<u8>, String> {
        self.check(blank, placed, draft)?;
        pdf::fill(blank, &placed.copies, draft.then_some(DRAFT))
    }

    fn check(&self, blank: &[u8], placed: &Placed, draft: bool) -> Result<(), String> {
        let Some(official) = &self.sha256 else {
            return Err(format!("we can't fill in {} yet", self.title()));
        };
        let hash: String = Sha256::digest(blank)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        if hash != *official {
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
        Ok(())
    }
}

/// Several forms as one PDF to print, in this order, which nobody can edit. Each comes with its
/// official PDF. The same rules decide whether it can be final.
pub fn bind(forms: &[(&Form, &Placed, &[u8])], draft: bool) -> Result<Vec<u8>, String> {
    let mut filled = Vec::new();
    for (form, placed, blank) in forms {
        form.check(blank, placed, draft)?;
        filled.push((*blank, placed.copies.as_slice()));
    }
    pdf::bind(&filled, draft.then_some(DRAFT))
}
