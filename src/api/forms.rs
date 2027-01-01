//! The official forms for a return: whether each is ready, and the filled PDF.

use super::reply::{About, Address, Blocker, ByHand, Filing, FormStatus, Forms, Gap, Link, Step};
use super::{evaluation, json, read};
use crate::engine::{FactKey, FactRef, Money, Ruleset, Scope, Source, Subject, Value};
use crate::forms::{self, Detail, Filer, Form, Placed};
use crate::rulebook::{FinalResult, RESULTS};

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
    let mut filings = Vec::new();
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
        for result in RESULTS {
            filings.push(Filing::new(&filer, result, &statuses)?);
        }
    }
    json(&Forms {
        forms: statuses,
        filings,
    })
}

/// Every form that one agency gets, as one PDF to print, in the order they are filed. Nothing in it
/// can be edited. `agency` and `of` are as in the reply from `forms`, and `blanks` are the names of
/// the forms the return needs, each with its official PDF.
///
/// A final PDF is refused unless the whole return is finished. A draft has the forms that we know
/// the return needs and can fill in, and says that it is a draft on every page.
pub fn package(
    saved: &str,
    agency: &str,
    of: &str,
    draft: bool,
    blanks: &[(String, &[u8])],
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
    let mut found = Vec::new();
    for form in forms::for_year(ruleset.year())? {
        if form.agency() != agency {
            continue;
        }
        let placed = form.place(&filer, &results());
        let known = placed.needed == Some(true) && form.sha256.is_some();
        if placed.needed == Some(false) || (draft && !known) {
            continue;
        }
        let blank = blanks.iter().find(|(name, _)| name == form.name());
        let blank = match blank {
            Some((_, blank)) => *blank,
            None if known => return Err(format!("the official {} is missing", form.title())),
            // This is refused below, with the reason.
            None => &[],
        };
        found.push((form, placed, blank));
    }
    let found: Vec<_> = (found.iter())
        .map(|(form, placed, blank)| (form, placed, *blank))
        .collect();
    forms::bind(&found, draft)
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

impl Filing {
    fn new(filer: &Filer, result: &FinalResult, forms: &[FormStatus]) -> Result<Self, String> {
        let of = format!("return/{}", filer.tax_return.id.as_str());
        let agency = result.refund.namespace();
        let mut own = (forms.iter()).filter(|form| form.agency == agency && form.of == of);
        let subject = Subject::Return(filer.tax_return.id.clone());
        let owed = filer.ruleset.fact(result.owed);
        let owed = owed.and_then(|info| FactRef::about(info, subject.clone()));
        let owed = owed.and_then(|fact| filer.evaluation.result(&fact).ok());
        let owed = owed.map(|owed| owed != Value::Money(Money::ZERO));
        let ready = owed.is_some() && own.all(|form| form.needed == Some(false) || form.ready);

        let filing = forms::filing(agency, filer.ruleset.year())?;
        let has = |list: &str| {
            let mut facts = filer.ruleset.facts();
            if let Some(info) = facts.find(|info| info.key.as_str() == list) {
                let below = filer.evaluation.below(&subject, info.scope).items;
                let mut amounts = (below.into_iter())
                    .filter_map(|item| FactRef::about(info, item))
                    .filter_map(|fact| filer.evaluation.result(&fact).ok());
                return Ok(amounts.any(|amount| {
                    !matches!(amount, Value::Money(Money::ZERO) | Value::Bool(false))
                }));
            }
            let mut scopes = filer.ruleset.lists().iter().map(|list| list.scope);
            let scope = scopes
                .find(|scope| matches!(scope, Scope::Item(key) if key.as_str() == list))
                .ok_or_else(|| format!("filing.json: there is no list `{list}`"))?;
            Ok::<bool, String>(!filer.evaluation.below(&subject, scope).items.is_empty())
        };
        let mut steps = Vec::new();
        for step in filing.steps {
            let with = step.with.as_deref().map_or(Ok(true), has)?;
            if ready && with && (!step.owed || owed == Some(true)) {
                steps.push(Step {
                    title: step.title,
                    what: step.what,
                    cite: step.cite,
                    link: step.link.map(Link::new),
                });
            }
        }
        Ok(Self {
            agency,
            of,
            name: result.name,
            ready,
            owed,
            steps,
            source: Link::new(filing.source),
            addresses: (filing.addresses.into_iter())
                .map(|address| Address {
                    states: address.states,
                    with_payment: address.with_payment,
                    without_payment: address.without_payment,
                })
                .collect(),
            address_cite: filing.address_cite,
            check: Link::new(filing.check),
        })
    }
}

impl Link {
    fn new(link: forms::Link) -> Self {
        Self {
            what: link.what,
            url: link.url,
        }
    }
}

impl FormStatus {
    fn new(form: &Form, of: String, placed: &Placed) -> Self {
        let blocked = placed.blocked.as_ref();
        let details = |test: fn(&Detail) -> bool| -> Vec<About> {
            let details = placed.details.iter().filter(|detail| test(detail));
            details.map(|detail| About::new(&detail.fact)).collect()
        };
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
            details: details(|_| true),
            blank: details(|detail| !detail.known && !detail.may_be_blank),
            by_hand: (placed.by_hand.iter())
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
