//! Income, up to adjusted gross income.

use super::unhandled::{
    ExcessDeferrals, ForeignAccounts, SelfEmploymentTax, SpecialInterest, SpecialW2Box,
    SpecialW2Code, UnexplainedW2Amount,
};
use super::{Adjustments, Agi, OtherIncome, TaxableInterest, TotalIncome, Wages};
use crate::engine::{Eval, In, List, Money, Return, RoundTo, Rounding, Rule, read_all, rule};
use crate::facts::{InterestForms, W2s, interest_forms, w2s};

// Cents are added first, and only the total is rounded.
#[rule(
    fact = Wages,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 1a; Rounding Off to Whole Dollars",
)]
fn wages(
    forms: List<W2s, w2s::Wages>,
    boxes: In<SpecialW2Box>,
    codes: In<SpecialW2Code>,
    unexplained: In<UnexplainedW2Amount>,
    deferrals: In<ExcessDeferrals>,
) -> Eval<Money> {
    read_all!(boxes, codes, unexplained, deferrals)?;
    Ok(forms
        .sum(w2s::Wages)?
        .round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = TaxableInterest,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 2b; Instructions for Schedule B, Parts I and III",
)]
fn taxable_interest(
    ordinary: List<InterestForms, interest_forms::Interest>,
    us_bonds: List<InterestForms, interest_forms::UsBondInterest>,
    special: In<SpecialInterest>,
    foreign: In<ForeignAccounts>,
) -> Eval<Money> {
    read_all!(special, foreign)?;
    let total =
        ordinary.sum(interest_forms::Interest)? + us_bonds.sum(interest_forms::UsBondInterest)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(fact = TotalIncome, scope = Return, years = 2023.., cite = "Form 1040, line 9")]
fn total_income(
    wages: In<Wages>,
    interest: In<TaxableInterest>,
    other: In<OtherIncome>,
) -> Eval<Money> {
    let (wages, interest, other) = read_all!(wages, interest, other)?;
    Ok(wages + interest + other)
}

#[rule(
    fact = Agi,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, line 11 (line 11a in 2025)",
)]
// Half of self-employment tax would be an adjustment, so it stops here and not at the tax.
fn agi(
    income: In<TotalIncome>,
    adjustments: In<Adjustments>,
    self_employment: In<SelfEmploymentTax>,
) -> Eval<Money> {
    let (income, adjustments, _) = read_all!(income, adjustments, self_employment)?;
    Ok(income - adjustments)
}

pub const RULES: &[Rule] = &[WAGES, TAXABLE_INTEREST, TOTAL_INCOME, AGI];
