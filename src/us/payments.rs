//! Payments, and the refund or amount owed.

use super::unhandled::{
    EarnedIncomeCredit, ExcessSocialSecurity, SpecialDividends, SpecialInterest,
};
use super::{
    AdditionalMedicareWithheld, AmountOwed, OtherPayments, Refund, RefundableCredits,
    TotalPayments, TotalTax, TotalWithheld, WithheldFromWages, WithheldOn1099s,
};
use crate::engine::{Eval, In, List, Money, Return, RoundTo, Rounding, Rule, read_all, rule};
use crate::facts::{
    BenefitForms, DividendForms, InterestForms, RetirementForms, W2s, benefit_forms,
    dividend_forms, interest_forms, retirement_forms, w2s,
};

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
    fact = WithheldOn1099s,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 25b",
)]
fn withheld_on_1099s(
    interest: List<InterestForms, interest_forms::FederalWithheld>,
    dividends: List<DividendForms, dividend_forms::FederalWithheld>,
    retirement: List<RetirementForms, retirement_forms::FederalWithheld>,
    benefits: List<BenefitForms, benefit_forms::FederalWithheld>,
    special_interest: In<SpecialInterest>,
    special_dividends: In<SpecialDividends>,
) -> Eval<Money> {
    read_all!(special_interest, special_dividends)?;
    let total = interest.sum(interest_forms::FederalWithheld)?
        + dividends.sum(dividend_forms::FederalWithheld)?
        + retirement.sum(retirement_forms::FederalWithheld)?
        + benefits.sum(benefit_forms::FederalWithheld)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = TotalWithheld,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, line 25d",
)]
fn total_withheld(
    wages: In<WithheldFromWages>,
    other_forms: In<WithheldOn1099s>,
    medicare: In<AdditionalMedicareWithheld>,
) -> Eval<Money> {
    let (wages, other_forms, medicare) = read_all!(wages, other_forms, medicare)?;
    Ok(wages + other_forms + medicare)
}

#[rule(
    fact = TotalPayments,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, lines 25d to 33",
)]
fn total_payments(
    withheld: In<TotalWithheld>,
    other: In<OtherPayments>,
    credits: In<RefundableCredits>,
    earned_income: In<EarnedIncomeCredit>,
    social_security: In<ExcessSocialSecurity>,
) -> Eval<Money> {
    let (withheld, other, credits, ..) =
        read_all!(withheld, other, credits, earned_income, social_security)?;
    Ok(withheld + other + credits)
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
    WITHHELD_ON_1099S,
    TOTAL_WITHHELD,
    TOTAL_PAYMENTS,
    REFUND,
    AMOUNT_OWED,
];
