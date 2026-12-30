//! Payments, and the refund or amount owed.

use super::unhandled::{
    EarnedIncomeCredit, ExcessSocialSecurity, PaymentsUnderAnotherName, SpecialDividends,
    SpecialInterest,
};
use super::{
    AdditionalMedicareWithheld, AmountOwed, EstimatedPayments, ExtensionPayment, Refund,
    RefundableCredits, TotalPayments, TotalTax, TotalWithheld, WithheldFromWages, WithheldOn1099s,
};
use crate::engine::{Eval, In, List, Money, Return, RoundTo, Rounding, Rule, read_all, rule};
use crate::facts::{
    self, BenefitForms, DividendForms, InterestForms, RetirementForms, UnemploymentForms, W2s,
    benefit_forms, dividend_forms, interest_forms, retirement_forms, unemployment_forms, w2s,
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
    unemployment: List<UnemploymentForms, unemployment_forms::FederalWithheld>,
    special_interest: In<SpecialInterest>,
    special_dividends: In<SpecialDividends>,
) -> Eval<Money> {
    read_all!(special_interest, special_dividends)?;
    let total = interest.sum(interest_forms::FederalWithheld)?
        + dividends.sum(dividend_forms::FederalWithheld)?
        + retirement.sum(retirement_forms::FederalWithheld)?
        + benefits.sum(benefit_forms::FederalWithheld)?
        + unemployment.sum(unemployment_forms::FederalWithheld)?;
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

// The amounts are only asked for once someone says that they paid something directly.
#[rule(
    fact = EstimatedPayments,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 26",
)]
fn estimated_payments(
    any: In<facts::MadeOtherPayments>,
    paid: In<facts::EstimatedPayments>,
    another_name: In<PaymentsUnderAnotherName>,
) -> Eval<Money> {
    if !any.get()? {
        return Ok(Money::ZERO);
    }
    let paid = paid.get()?;
    if paid != Money::ZERO {
        another_name.get()?;
    }
    Ok(paid.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = ExtensionPayment,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Schedule 3 (Form 1040), line 10",
)]
fn extension_payment(
    any: In<facts::MadeOtherPayments>,
    paid: In<facts::ExtensionPayment>,
) -> Eval<Money> {
    if !any.get()? {
        return Ok(Money::ZERO);
    }
    Ok(paid.get()?.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = TotalPayments,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, lines 25d to 33",
)]
fn total_payments(
    withheld: In<TotalWithheld>,
    estimated: In<EstimatedPayments>,
    extension: In<ExtensionPayment>,
    credits: In<RefundableCredits>,
    earned_income: In<EarnedIncomeCredit>,
    social_security: In<ExcessSocialSecurity>,
) -> Eval<Money> {
    let (withheld, estimated, extension, credits, ..) = read_all!(
        withheld,
        estimated,
        extension,
        credits,
        earned_income,
        social_security
    )?;
    Ok(withheld + estimated + extension + credits)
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
    ESTIMATED_PAYMENTS,
    EXTENSION_PAYMENT,
    TOTAL_PAYMENTS,
    REFUND,
    AMOUNT_OWED,
];
