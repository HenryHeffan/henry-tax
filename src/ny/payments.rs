//! Total New York tax, payments, and the refund or amount owed.

use super::unhandled::{EarnedIncomeCredit, OtherPayments, WithheldFromInterest, Yonkers};
use super::{
    AmountOwed, Refund, RefundableCredits, StateWithheld, TaxAfterCredits, TotalPayments, TotalTax,
    UseTax, city,
};
use crate::engine::{Eval, In, List, Money, Return, RoundTo, Rounding, Rule, read_all, rule};
use crate::facts::w2s::{localities, states};
use crate::facts::{State, TaxPlace, w2s};

#[rule(
    fact = TotalTax,
    scope = Return,
    years = 2023..,
    cite = "Form IT-201, lines 46 and 58 to 62",
)]
fn total_tax(
    state: In<TaxAfterCredits>,
    city: In<city::TaxAfterCredits>,
    use_tax: In<UseTax>,
    yonkers: In<Yonkers>,
) -> Eval<Money> {
    let (state, city, use_tax, _) = read_all!(state, city, use_tax, yonkers)?;
    Ok(state + city + use_tax)
}

#[rule(
    fact = StateWithheld,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 72",
)]
pub fn state_withheld(rows: List<w2s::States, (states::State, states::Withheld)>) -> Eval<Money> {
    let total = rows
        .only(states::State, |state| state == State::NY)
        .sum(states::Withheld)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

// Someone who isn't a city resident still gets back tax withheld by mistake.
#[rule(
    fact = city::Withheld,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 73",
)]
pub fn city_withheld(
    rows: List<w2s::Localities, (localities::Place, localities::Withheld)>,
) -> Eval<Money> {
    let total = rows
        .only(localities::Place, |place| place == TaxPlace::NewYorkCity)
        .sum(localities::Withheld)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = TotalPayments,
    scope = Return,
    years = 2023..,
    cite = "Form IT-201, lines 63 to 76",
)]
#[expect(clippy::too_many_arguments, reason = "one for each line that is added")]
fn total_payments(
    state: In<StateWithheld>,
    city: In<city::Withheld>,
    school: In<city::SchoolCredit>,
    school_rate: In<city::SchoolCreditRateReduction>,
    credits: In<RefundableCredits>,
    earned_income: In<EarnedIncomeCredit>,
    other: In<OtherPayments>,
    interest: In<WithheldFromInterest>,
) -> Eval<Money> {
    let (state, city, school, school_rate, credits, ..) = read_all!(
        state,
        city,
        school,
        school_rate,
        credits,
        earned_income,
        other,
        interest
    )?;
    Ok(state + city + school + school_rate + credits)
}

#[rule(fact = Refund, scope = Return, years = 2023.., cite = "Form IT-201, lines 77 and 78")]
fn refund(payments: In<TotalPayments>, tax: In<TotalTax>) -> Eval<Money> {
    let (payments, tax) = read_all!(payments, tax)?;
    Ok((payments - tax).max(Money::ZERO))
}

#[rule(fact = AmountOwed, scope = Return, years = 2023.., cite = "Form IT-201, line 80")]
fn amount_owed(payments: In<TotalPayments>, tax: In<TotalTax>) -> Eval<Money> {
    let (payments, tax) = read_all!(payments, tax)?;
    Ok((tax - payments).max(Money::ZERO))
}

pub const RULES: &[Rule] = &[
    TOTAL_TAX,
    STATE_WITHHELD,
    CITY_WITHHELD,
    TOTAL_PAYMENTS,
    REFUND,
    AMOUNT_OWED,
];
