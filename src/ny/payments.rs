//! Total New York tax, payments, and the refund or amount owed.

use super::unhandled::{EarnedIncomeCredit, OtherPayments, WithheldOn1099s, Yonkers};
use super::{
    AmountOwed, Refund, RefundableCredits, StateWithheld, TaxAfterCredits, TotalLocalTax,
    TotalPayments, TotalStateTax, TotalTax, UseTax, city,
};
use crate::engine::{Eval, In, List, Money, Return, RoundTo, Rounding, Rule, read_all, rule};
use crate::facts::w2s::{localities, states};
use crate::facts::{State, TaxPlace, retirement_forms, w2s};

// The other state taxes on line 45 stop the return.
#[rule(
    fact = TotalStateTax,
    scope = Return,
    years = 2023..,
    cite = "Form IT-201, lines 45 and 46",
)]
fn total_state_tax(tax: In<TaxAfterCredits>) -> Eval<Money> {
    tax.get()
}

#[rule(
    fact = TotalLocalTax,
    scope = Return,
    years = 2023..,
    cite = "Form IT-201, line 58",
)]
fn total_local_tax(city: In<city::TaxAfterCredits>, yonkers: In<Yonkers>) -> Eval<Money> {
    let (city, _) = read_all!(city, yonkers)?;
    Ok(city)
}

#[rule(
    fact = TotalTax,
    scope = Return,
    years = 2023..,
    cite = "Form IT-201, lines 59 to 62",
)]
fn total_tax(
    state: In<TotalStateTax>,
    local: In<TotalLocalTax>,
    use_tax: In<UseTax>,
) -> Eval<Money> {
    let (state, local, use_tax) = read_all!(state, local, use_tax)?;
    Ok(state + local + use_tax)
}

#[rule(
    fact = StateWithheld,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 72",
)]
pub fn state_withheld(
    wages: List<w2s::States, (states::State, states::Withheld)>,
    retirement: List<
        retirement_forms::States,
        (
            retirement_forms::states::State,
            retirement_forms::states::Withheld,
        ),
    >,
) -> Eval<Money> {
    let new_york = |state| state == State::NY;
    let wages = wages.only(states::State, new_york).sum(states::Withheld)?;
    let retirement = retirement
        .only(retirement_forms::states::State, new_york)
        .sum(retirement_forms::states::Withheld)?;
    let total = wages + retirement;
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
    interest: In<WithheldOn1099s>,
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
    TOTAL_STATE_TAX,
    TOTAL_LOCAL_TAX,
    TOTAL_TAX,
    STATE_WITHHELD,
    CITY_WITHHELD,
    TOTAL_PAYMENTS,
    REFUND,
    AMOUNT_OWED,
];
