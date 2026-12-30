//! Payments, and the refund or amount owed.

use super::unhandled::{EarnedIncomeCredit, ExcessSocialSecurity, SpecialInterest};
use super::{
    AdditionalMedicareWithheld, AmountOwed, OtherPayments, Refund, RefundableCredits,
    TotalPayments, TotalTax, WithheldFromInterest, WithheldFromWages,
};
use crate::engine::{Eval, In, List, Money, Return, RoundTo, Rounding, Rule, read_all, rule};
use crate::facts::{InterestForms, W2s, interest_forms, w2s};

#[rule(
    fact = WithheldFromWages,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 25a",
)]
fn withheld_from_wages(forms: List<W2s, w2s::FederalWithheld>) -> Eval<Money> {
    let total = forms.sum(w2s::FederalWithheld)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = WithheldFromInterest,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 25b",
)]
fn withheld_from_interest(
    forms: List<InterestForms, interest_forms::FederalWithheld>,
    special: In<SpecialInterest>,
) -> Eval<Money> {
    special.get()?;
    let total = forms.sum(interest_forms::FederalWithheld)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = TotalPayments,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, lines 25d to 33",
)]
fn total_payments(
    wages: In<WithheldFromWages>,
    interest: In<WithheldFromInterest>,
    medicare: In<AdditionalMedicareWithheld>,
    other: In<OtherPayments>,
    credits: In<RefundableCredits>,
    earned_income: In<EarnedIncomeCredit>,
    social_security: In<ExcessSocialSecurity>,
) -> Eval<Money> {
    let (wages, interest, medicare, other, credits, ..) = read_all!(
        wages,
        interest,
        medicare,
        other,
        credits,
        earned_income,
        social_security
    )?;
    Ok(wages + interest + medicare + other + credits)
}

#[rule(fact = Refund, scope = Return, years = 2023.., cite = "Form 1040, lines 34 and 35a")]
fn refund(payments: In<TotalPayments>, tax: In<TotalTax>) -> Eval<Money> {
    let (payments, tax) = read_all!(payments, tax)?;
    Ok((payments - tax).max(Money::ZERO))
}

#[rule(fact = AmountOwed, scope = Return, years = 2023.., cite = "Form 1040, line 37")]
fn amount_owed(payments: In<TotalPayments>, tax: In<TotalTax>) -> Eval<Money> {
    let (payments, tax) = read_all!(payments, tax)?;
    Ok((tax - payments).max(Money::ZERO))
}

pub const RULES: &[Rule] = &[
    WITHHELD_FROM_WAGES,
    WITHHELD_FROM_INTEREST,
    TOTAL_PAYMENTS,
    REFUND,
    AMOUNT_OWED,
];
