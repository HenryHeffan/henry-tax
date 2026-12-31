//! Payments, and the refund or amount owed.

use super::numbers::SocialSecurityTaxLimit;
use super::unhandled::{
    ExcessSocialSecurity, PaymentsUnderAnotherName, SpecialDividends, SpecialInterest,
};
use super::{
    AdditionalMedicareWithheld, AmountOwed, EarnedIncomeCredit, EstimatedPayments,
    ExcessSocialSecurityCredit, ExtensionPayment, OtherPayments, OtherPaymentsAndCredits, Refund,
    RefundableCredits, RefundableOpportunityCredit, RefundedChildTaxCredit, TotalPayments,
    TotalTax, TotalWithheld, WithheldFromWages, WithheldOn1099s, found, person,
};
use crate::engine::{
    Eval, In, List, Money, Param, Person, Return, RoundTo, Rounding, Rule, join, read_all, rule,
};
use crate::facts::{
    self, BenefitForms, BrokerForms, DividendForms, InterestForms, RetirementForms,
    UnemploymentForms, W2s, benefit_forms, broker_forms, dividend_forms, interest_forms,
    retirement_forms, unemployment_forms, w2s,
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
#[expect(clippy::too_many_arguments, reason = "one for each kind of form")]
fn withheld_on_1099s(
    interest: List<InterestForms, interest_forms::FederalWithheld>,
    dividends: List<DividendForms, dividend_forms::FederalWithheld>,
    sales: List<BrokerForms, broker_forms::FederalWithheld>,
    retirement: List<RetirementForms, retirement_forms::FederalWithheld>,
    benefits: List<BenefitForms, benefit_forms::FederalWithheld>,
    unemployment: List<UnemploymentForms, unemployment_forms::FederalWithheld>,
    special_interest: In<SpecialInterest>,
    special_dividends: In<SpecialDividends>,
) -> Eval<Money> {
    read_all!(special_interest, special_dividends)?;
    let total = interest.sum(interest_forms::FederalWithheld)?
        + dividends.sum(dividend_forms::FederalWithheld)?
        + sales.sum(broker_forms::FederalWithheld)?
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
    fact = person::ExcessSocialSecurity,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 3, line 11",
)]
fn person_excess_social_security(
    limit: Param<SocialSecurityTaxLimit>,
    withheld: List<W2s, w2s::SocialSecurityWithheld>,
) -> Eval<Money> {
    let limit = limit.get()?;
    let withheld = withheld.sum(w2s::SocialSecurityWithheld)?;
    Ok((withheld - limit).max(Money::ZERO))
}

#[rule(
    fact = ExcessSocialSecurityCredit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 3, line 11",
)]
fn excess_social_security_credit(
    any: In<found::ExcessSocialSecurity>,
    people: List<Person, person::ExcessSocialSecurity>,
    from_one_employer: In<ExcessSocialSecurity>,
) -> Eval<Money> {
    if !any.get()? {
        return Ok(Money::ZERO);
    }
    let (excess, _) = join(
        people.sum(person::ExcessSocialSecurity),
        from_one_employer.get(),
    )?;
    Ok(excess.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = OtherPayments,
    scope = Return,
    years = 2023..,
    cite = "Schedule 3 (Form 1040), line 15",
)]
fn other_payments(
    extension: In<ExtensionPayment>,
    social_security: In<ExcessSocialSecurityCredit>,
) -> Eval<Money> {
    let (extension, social_security) = read_all!(extension, social_security)?;
    Ok(extension + social_security)
}

#[rule(
    fact = OtherPaymentsAndCredits,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, lines 27 to 32",
)]
fn other_payments_and_credits(
    earned_income: In<EarnedIncomeCredit>,
    children: In<RefundedChildTaxCredit>,
    education: In<RefundableOpportunityCredit>,
    credits: In<RefundableCredits>,
    others: In<OtherPayments>,
) -> Eval<Money> {
    let (earned_income, children, education, credits, others) =
        read_all!(earned_income, children, education, credits, others)?;
    Ok(earned_income + children + education + credits + others)
}

#[rule(
    fact = TotalPayments,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, line 33",
)]
fn total_payments(
    withheld: In<TotalWithheld>,
    estimated: In<EstimatedPayments>,
    others: In<OtherPaymentsAndCredits>,
) -> Eval<Money> {
    let (withheld, estimated, others) = read_all!(withheld, estimated, others)?;
    Ok(withheld + estimated + others)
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
    PERSON_EXCESS_SOCIAL_SECURITY,
    EXCESS_SOCIAL_SECURITY_CREDIT,
    OTHER_PAYMENTS,
    OTHER_PAYMENTS_AND_CREDITS,
    TOTAL_PAYMENTS,
    REFUND,
    AMOUNT_OWED,
];
