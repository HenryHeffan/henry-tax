//! The New York City income tax elimination credit (Form IT-270), for city residents with dependents
//! and a low income. From 2025.

use super::city::{
    CareCredit, EarnedIncomeCredit, Resident, TaxAfterCredits, TaxEliminationCredit,
};
use super::city_tax_elimination::{
    IncomeLeft, IncomeLimit, IncomeOverLimit, OtherCredits, Qualifies, Share, TaxLeft,
};
use super::numbers::{
    CityTaxEliminationIncomeLimit, CityTaxEliminationInvestmentLimit, CityTaxEliminationPhaseOut,
};
use super::{Dependents, needs};
use crate::engine::{
    Eval, In, Money, Param, Rate, Return, RoundTo, Rounding, Rule, read_all, rule,
};
use crate::facts::FilingStatus;
use crate::us;

// We don't handle the pass-through entity tax credits in question E.
#[rule(
    fact = Qualifies,
    scope = Return,
    years = 2025..,
    cite = "Form IT-270, Part 1; Instructions for Form IT-270, line D",
)]
fn qualifies(
    most_over: Param<CityTaxEliminationPhaseOut>,
    most_investments: Param<CityTaxEliminationInvestmentLimit>,
    resident: In<Resident>,
    dependents: In<Dependents>,
    tax: In<TaxAfterCredits>,
    over: In<IncomeOverLimit>,
    investments: In<us::InvestmentIncomeForCredit>,
) -> Eval<bool> {
    if !resident.get()? || dependents.get()? == 0 || tax.get()? == Money::ZERO {
        return Ok(false);
    }
    let (most_over, most_investments, over, investments) =
        read_all!(most_over, most_investments, over, investments)?;
    Ok(over <= most_over && investments <= most_investments)
}

#[rule(
    fact = IncomeLimit,
    scope = Return,
    years = 2025..,
    cite = "Form IT-270, line 2; Instructions for Form IT-270, line 2",
)]
fn income_limit(
    limits: Param<CityTaxEliminationIncomeLimit>,
    status: In<FilingStatus>,
    dependents: In<Dependents>,
) -> Eval<Money> {
    let (limits, status, dependents) = read_all!(limits, status, dependents)?;
    let row = Money::dollars(dependents.into());
    Ok(limits(status)
        .at(row)
        .round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(fact = IncomeOverLimit, scope = Return, years = 2025.., cite = "Form IT-270, line 3")]
fn income_over_limit(agi: In<us::Agi>, limit: In<IncomeLimit>) -> Eval<Money> {
    let (agi, limit) = read_all!(agi, limit)?;
    Ok((agi - limit).max(Money::ZERO))
}

#[rule(fact = IncomeLeft, scope = Return, years = 2025.., cite = "Form IT-270, line 4")]
fn income_left(most: Param<CityTaxEliminationPhaseOut>, over: In<IncomeOverLimit>) -> Eval<Money> {
    let (most, over) = read_all!(most, over)?;
    Ok((most - over).max(Money::ZERO))
}

#[rule(fact = Share, scope = Return, years = 2025.., cite = "Form IT-270, line 5")]
fn share(most: Param<CityTaxEliminationPhaseOut>, left: In<IncomeLeft>) -> Eval<Rate> {
    let (most, left) = read_all!(most, left)?;
    Ok(Rate::ratio(left, most, 4, Rounding::HalfUp).unwrap_or(Rate::ZERO))
}

#[rule(fact = OtherCredits, scope = Return, years = 2025.., cite = "Form IT-270, lines 7 to 9")]
fn other_credits(care: In<CareCredit>, earned_income: In<EarnedIncomeCredit>) -> Eval<Money> {
    let (care, earned_income) = read_all!(care, earned_income)?;
    Ok(care + earned_income)
}

#[rule(fact = TaxLeft, scope = Return, years = 2025.., cite = "Form IT-270, lines 6 to 10")]
fn tax_left(tax: In<TaxAfterCredits>, credits: In<OtherCredits>) -> Eval<Money> {
    let (tax, credits) = read_all!(tax, credits)?;
    Ok((tax - credits).max(Money::ZERO))
}

#[rule(
    fact = TaxEliminationCredit,
    scope = Return,
    years = 2025..,
    cite = "Form IT-270, line 11; Form IT-201, line 70a",
)]
fn tax_elimination_credit(
    qualifies: In<Qualifies>,
    tax: In<TaxLeft>,
    share: In<Share>,
) -> Eval<Money> {
    if !qualifies.get()? {
        return Ok(Money::ZERO);
    }
    let (tax, share) = read_all!(tax, share)?;
    Ok((tax * share).round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = needs::It270,
    scope = Return,
    years = 2025..,
    cite = "Instructions for Form IT-270, How to claim this credit",
)]
fn needs_it270(credit: In<TaxEliminationCredit>) -> Eval<bool> {
    Ok(credit.get()? != Money::ZERO)
}

pub const RULES: &[Rule] = &[
    QUALIFIES,
    INCOME_LIMIT,
    INCOME_OVER_LIMIT,
    INCOME_LEFT,
    SHARE,
    OTHER_CREDITS,
    TAX_LEFT,
    TAX_ELIMINATION_CREDIT,
    NEEDS_IT270,
];
