//! The official forms for a return: whether each is ready, and the filled PDF.

use super::reply::{About, Blocker, ByHand, FormStatus, Forms, Gap};
use super::{evaluation, json, read};
use crate::engine::{FactKey, Ruleset};
use crate::forms::{self, Filer, Form, Placed};
use crate::rulebook::RESULTS;

/// Every form for a saved return, and what stops each from being final.
pub fn forms(saved: &str) -> Result<String, String> {
    let (saved, ruleset) = match read(saved) {
        Ok(read) => read,
        Err(failed) => return json(&failed),
    };
    let evaluation = match evaluation(&ruleset, &saved) {
        Ok(evaluation) => evaluation,
        Err(failed) => return json(&failed),
    };
    let mut statuses = Vec::new();
    for tax_return in saved.answers.returns() {
        let filer = Filer {
            ruleset: &ruleset,
            evaluation: &evaluation,
            tax_return,
        };
        for form in forms::for_year(ruleset.year())? {
            let placed = form.place(&filer, &results());
            let of = format!("return/{}", tax_return.id.as_str());
            statuses.push(FormStatus::new(&form, of, &placed));
        }
    }
    json(&Forms { forms: statuses })
}

/// One form, filled in. `form` and `of` are as in the reply from `forms`, and `blank` is the
/// official PDF.
///
/// A final PDF is refused while anything on the form is missing or unsupported. A draft leaves
/// that out, and says that it is a draft on every page.
pub fn pdf(
    saved: &str,
    form: &str,
    of: &str,
    draft: bool,
    blank: &[u8],
) -> Result<Vec<u8>, String> {
    let (saved, ruleset) = read(saved).map_err(|failed| failed.lines())?;
    let evaluation = evaluation(&ruleset, &saved).map_err(|failed| failed.lines())?;
    let mut returns = saved.answers.returns().iter();
    let tax_return = returns
        .find(|known| of.strip_prefix("return/") == Some(known.id.as_str()))
        .ok_or_else(|| format!("there is no `{of}` in this file"))?;
    let filer = Filer {
        ruleset: &ruleset,
        evaluation: &evaluation,
        tax_return,
    };
    let form = find(&ruleset, form)?;
    form.fill(blank, &form.place(&filer, &results()), draft)
}

fn find(ruleset: &Ruleset, name: &str) -> Result<Form, String> {
    let year = ruleset.year();
    let mut forms = forms::for_year(year)?.into_iter();
    forms
        .find(|form| form.name() == name)
        .ok_or_else(|| format!("there is no form `{name}` for {year}"))
}

fn results() -> Vec<FactKey> {
    let results = RESULTS.iter();
    results
        .flat_map(|result| [result.refund, result.owed])
        .collect()
}

impl FormStatus {
    fn new(form: &Form, of: String, placed: &Placed) -> Self {
        let blocked = placed.blocked.as_ref();
        Self {
            form: form.name(),
            title: form.title().to_owned(),
            agency: form.agency(),
            of,
            pdf: form.sha256.is_some().then(|| format!("{}.pdf", form.path)),
            sha256: form.sha256.clone(),
            needed: placed.needed,
            ready: form.is_ready(placed),
            blocked: Blocker {
                missing: blocked.map_or_else(Vec::new, |blocked| {
                    blocked.missing_facts().iter().map(About::new).collect()
                }),
                unsupported: blocked.map_or_else(Vec::new, |blocked| {
                    blocked.gaps().iter().map(Gap::new).collect()
                }),
            },
            problems: placed.problems.clone(),
            by_hand: (form.by_hand().iter())
                .map(|line| ByHand {
                    label: line.label.clone(),
                    what: line.what.clone(),
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests;
