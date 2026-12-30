//! Retirement income that New York doesn't tax.

use super::numbers::{PensionExclusionBirthYear, PensionExclusionLimit};
use super::unhandled::UnclearPension;
use super::{GovernmentPensions, PensionExclusion, found, person};
use crate::engine::{
    Date, Eval, In, List, Money, Param, Person, Return, RoundTo, Rounding, Rule, any_known, join,
    outcomes, read_all, rule,
};
use crate::facts::person::BirthDate;
use crate::facts::retirement_forms::{Code, Gross, Ira, Source, Taxable};
use crate::facts::{RetirementForms, RetirementSource};
use crate::us::retirement::is_taxed;

// An IRA isn't one, even if the money came from one. That stops the return below.
#[rule(
    fact = GovernmentPensions,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 26",
)]
fn government_pensions(forms: List<RetirementForms, (Code, Source, Ira, Taxable)>) -> Eval<Money> {
    let total = forms
        .only(Code, is_taxed)
        .only(Source, |source| {
            source == RetirementSource::GovernmentPension
        })
        .only(Ira, |yes| !yes)
        .sum(Taxable)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = person::OtherRetirementIncome,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 29",
)]
fn other_retirement_income(
    iras: List<RetirementForms, (Code, Source, Ira, Gross)>,
    plans: List<RetirementForms, (Code, Source, Ira, Taxable)>,
) -> Eval<Money> {
    let regular = |source| source == RetirementSource::IraOrRegularPayments;
    let iras = iras
        .only(Code, is_taxed)
        .only(Source, regular)
        .only(Ira, |yes| yes)
        .sum(Gross);
    let plans = plans
        .only(Code, is_taxed)
        .only(Source, regular)
        .only(Ira, |yes| !yes)
        .sum(Taxable);
    let (iras, plans) = join(iras, plans)?;
    Ok((iras + plans).round(RoundTo::Dollar, Rounding::HalfUp))
}

/// How old someone was, as far as this exclusion is concerned.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Age {
    /// 59½ before the year started.
    Old,
    /// Turned 59½ during the year.
    Between,
    Young,
}

fn age(born: Date, birth_year: u32) -> Age {
    let born = (u32::from(born.year()), born.month(), born.day());
    if born < (birth_year, 7, 1) {
        Age::Old
    } else if born < (birth_year + 1, 7, 2) {
        // Including both days that could be the last, so that nobody gets it by mistake.
        Age::Between
    } else {
        Age::Young
    }
}

#[rule(
    fact = person::PensionExclusion,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 29",
)]
fn pension_exclusion_for_one(
    limit: Param<PensionExclusionLimit>,
    birth_year: Param<PensionExclusionBirthYear>,
    income: In<person::OtherRetirementIncome>,
    born: In<BirthDate>,
) -> Eval<Money> {
    let (limit, birth_year, income, born) = read_all!(limit, birth_year, income, born)?;
    Ok(match age(born, birth_year) {
        Age::Old => income.min(limit),
        Age::Between | Age::Young => Money::ZERO,
    })
}

#[rule(
    fact = person::Turned59AndAHalf,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 29",
)]
fn turned_59_and_a_half(
    birth_year: Param<PensionExclusionBirthYear>,
    income: In<person::OtherRetirementIncome>,
    born: In<BirthDate>,
) -> Eval<bool> {
    let (birth_year, income, born) = read_all!(birth_year, income, born)?;
    Ok(income != Money::ZERO && age(born, birth_year) == Age::Between)
}

#[rule(
    fact = PensionExclusion,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 29",
)]
fn pension_exclusion(
    people: List<Person, person::PensionExclusion>,
    unclear: In<UnclearPension>,
) -> Eval<Money> {
    unclear.get()?;
    people.sum(person::PensionExclusion)
}

#[rule(
    fact = found::UnclearPension,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 29",
)]
fn unclear_pension(
    turned: List<Person, person::Turned59AndAHalf>,
    unclear: List<Person, person::UnclearRetirementIncome>,
) -> Eval<bool> {
    any_known([
        turned.any(person::Turned59AndAHalf, |yes| yes),
        unclear.any(person::UnclearRetirementIncome, |yes| yes),
    ])
}

// Money of a government pension that was moved to an IRA can be partly left out at any age. The rest
// only matters to someone who is old enough.
#[rule(
    fact = person::UnclearRetirementIncome,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 29",
)]
fn unclear_retirement_income(
    birth_year: Param<PensionExclusionBirthYear>,
    born: In<BirthDate>,
    iras: List<RetirementForms, (Code, Source, Ira)>,
    forms: List<RetirementForms, (Code, Source)>,
) -> Eval<bool> {
    let moved = iras
        .only(Code, is_taxed)
        .only(Source, |source| {
            source == RetirementSource::GovernmentPension
        })
        .any(Ira, |yes| yes)?;
    if moved {
        return Ok(true);
    }
    let some = forms
        .only(Code, is_taxed)
        .any(Source, |source| source == RetirementSource::SomethingElse)?;
    if !some {
        return Ok(false);
    }
    let (birth_year, born) = read_all!(birth_year, born)?;
    Ok(age(born, birth_year) != Age::Young)
}

outcomes! {
    crate::facts::RetirementSource {
        GovernmentPension => GOVERNMENT_PENSIONS,
        IraOrRegularPayments => OTHER_RETIREMENT_INCOME,
        SomethingElse => UNCLEAR_RETIREMENT_INCOME,
    }
}

pub const RULES: &[Rule] = &[
    GOVERNMENT_PENSIONS,
    OTHER_RETIREMENT_INCOME,
    PENSION_EXCLUSION_FOR_ONE,
    TURNED_59_AND_A_HALF,
    PENSION_EXCLUSION,
    UNCLEAR_PENSION,
    UNCLEAR_RETIREMENT_INCOME,
];

#[cfg(test)]
mod tests;
