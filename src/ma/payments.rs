//! What was already paid, and the refund or amount owed.

use super::numbers::EarnedIncomeCreditRate;
use super::unhandled::{ManyDependents, OverpaidFamilyLeave, SeniorCredit, WithheldOnInvestments};
use super::{
    AmountOwed, EarnedIncomeCredit, EstimatedPayments, ExtensionPayment, FamilyCredit,
    OtherWithheld, Refund, RefundApplied, TotalPayments, TotalRefundableCredits, TotalTax,
    TotalWithheld, WagesWithheld, retirement_form_state, unemployment_form,
};
use crate::engine::{
    Eval, In, List, Money, Param, Return, RoundTo, Rounding, Rule, join, read_all, rule,
};
use crate::facts::{
    self, State, UnemploymentForms, massachusetts, retirement_forms, unemployment_forms, w2s,
};
use crate::us;

fn dollars(amount: Money) -> Money {
    amount.round(RoundTo::Dollar, Rounding::HalfUp)
}

#[rule(
    fact = WagesWithheld,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 38a, and Whole Dollar Method Required",
)]
pub fn wages_withheld(
    rows: List<w2s::States, (w2s::states::State, w2s::states::Withheld)>,
) -> Eval<Money> {
    let total = rows
        .only(w2s::states::State, |state| state == State::MA)
        .sum(w2s::states::Withheld)?;
    Ok(dollars(total))
}

#[rule(
    fact = OtherWithheld,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 38b, and Whole Dollar Method Required",
)]
fn other_withheld(
    retirement: List<
        retirement_forms::States,
        (
            retirement_forms::states::State,
            retirement_forms::states::Withheld,
        ),
    >,
    unemployment: List<
        UnemploymentForms,
        (unemployment_forms::State, unemployment_forms::StateWithheld),
    >,
) -> Eval<Money> {
    let retirement = retirement
        .only(retirement_forms::states::State, |state| state == State::MA)
        .sum(retirement_forms::states::Withheld);
    let unemployment = unemployment
        .only(unemployment_forms::State, |state| state == State::MA)
        .sum(unemployment_forms::StateWithheld);
    let (retirement, unemployment) = join(retirement, unemployment)?;
    Ok(dollars(retirement + unemployment))
}

// The form has a row for each payer.
#[rule(
    fact = retirement_form_state::Withheld,
    scope = retirement_forms::States,
    years = 2023..,
    cite = "Schedule 62-WH, Part 1, column c; Form 1 Instructions, Whole Dollar Method Required",
)]
fn retirement_form_withheld(amount: In<retirement_forms::states::Withheld>) -> Eval<Money> {
    amount.get().map(dollars)
}

#[rule(
    fact = unemployment_form::Withheld,
    scope = UnemploymentForms,
    years = 2025..,
    cite = "Schedule 62-WH (2025), Part 1, column c",
)]
fn unemployment_withheld(
    state: In<unemployment_forms::State>,
    amount: In<unemployment_forms::StateWithheld>,
) -> Eval<Money> {
    if state.get()? == State::MA {
        amount.get().map(dollars)
    } else {
        Ok(Money::ZERO)
    }
}

#[rule(
    fact = unemployment_form::Payer,
    scope = UnemploymentForms,
    years = 2025..,
    cite = "Schedule 62-WH (2025), Part 1, column a",
)]
fn unemployment_payer(
    withheld: In<unemployment_form::Withheld>,
    answer: In<unemployment_forms::Payer>,
) -> Eval<String> {
    if withheld.get()? == Money::ZERO {
        Ok(String::new())
    } else {
        answer.get()
    }
}

#[rule(
    fact = unemployment_form::PayerId,
    scope = UnemploymentForms,
    years = 2025..,
    cite = "Schedule 62-WH (2025), Part 1, column b",
)]
fn unemployment_payer_id(
    withheld: In<unemployment_form::Withheld>,
    answer: In<unemployment_forms::PayerId>,
) -> Eval<String> {
    if withheld.get()? == Money::ZERO {
        Ok(String::new())
    } else {
        answer.get()
    }
}

#[rule(
    fact = TotalWithheld,
    scope = Return,
    years = 2023..,
    cite = "Form 1, line 38",
)]
fn total_withheld(
    wages: In<WagesWithheld>,
    other: In<OtherWithheld>,
    investments: In<WithheldOnInvestments>,
) -> Eval<Money> {
    let (wages, other, _) = read_all!(wages, other, investments)?;
    Ok(wages + other)
}

// The next three are only asked for once someone says that they paid something directly.
#[rule(
    fact = RefundApplied,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 39",
)]
fn refund_applied(
    any: In<facts::MadeOtherPayments>,
    paid: In<massachusetts::RefundApplied>,
) -> Eval<Money> {
    if any.get()? {
        paid.get().map(dollars)
    } else {
        Ok(Money::ZERO)
    }
}

#[rule(
    fact = EstimatedPayments,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 40",
)]
fn estimated_payments(
    any: In<facts::MadeOtherPayments>,
    paid: In<massachusetts::EstimatedPayments>,
) -> Eval<Money> {
    if any.get()? {
        paid.get().map(dollars)
    } else {
        Ok(Money::ZERO)
    }
}

#[rule(
    fact = ExtensionPayment,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 41",
)]
fn extension_payment(
    any: In<facts::MadeOtherPayments>,
    paid: In<massachusetts::ExtensionPayment>,
) -> Eval<Money> {
    if any.get()? {
        paid.get().map(dollars)
    } else {
        Ok(Money::ZERO)
    }
}

#[rule(
    fact = EarnedIncomeCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 43",
)]
fn earned_income_credit(
    rate: Param<EarnedIncomeCreditRate>,
    federal: In<us::EarnedIncomeCredit>,
) -> Eval<Money> {
    let (rate, federal) = read_all!(rate, federal)?;
    Ok((federal * rate).round(RoundTo::Dollar, Rounding::HalfUp))
}

// The other refundable credits stop the return.
#[rule(
    fact = TotalRefundableCredits,
    scope = Return,
    years = 2023..,
    cite = "Form 1, lines 43 to 48",
)]
fn total_refundable_credits(
    earned_income: In<EarnedIncomeCredit>,
    family: In<FamilyCredit>,
    senior: In<SeniorCredit>,
) -> Eval<Money> {
    let (earned_income, family, _) = read_all!(earned_income, family, senior)?;
    Ok(earned_income + family)
}

// Too many dependents for the form changes no amount, so only the result stops.
#[rule(
    fact = TotalPayments,
    scope = Return,
    years = 2023..,
    cite = "Form 1, lines 38 to 50 (to 51 in 2025)",
)]
fn total_payments(
    withheld: In<TotalWithheld>,
    refund: In<RefundApplied>,
    estimated: In<EstimatedPayments>,
    extension: In<ExtensionPayment>,
    credits: In<TotalRefundableCredits>,
    family_leave: In<OverpaidFamilyLeave>,
    many: In<ManyDependents>,
) -> Eval<Money> {
    let (withheld, refund, estimated, extension, credits, ..) = read_all!(
        withheld,
        refund,
        estimated,
        extension,
        credits,
        family_leave,
        many
    )?;
    Ok(withheld + refund + estimated + extension + credits)
}

#[rule(
    fact = Refund,
    scope = Return,
    years = 2023..,
    cite = "Form 1, lines 51 to 53 (52 to 54 in 2025)",
)]
fn refund(payments: In<TotalPayments>, tax: In<TotalTax>) -> Eval<Money> {
    let (payments, tax) = read_all!(payments, tax)?;
    Ok((payments - tax).max(Money::ZERO))
}

#[rule(
    fact = AmountOwed,
    scope = Return,
    years = 2023..,
    cite = "Form 1, line 54 (55 in 2025)",
)]
fn amount_owed(payments: In<TotalPayments>, tax: In<TotalTax>) -> Eval<Money> {
    let (payments, tax) = read_all!(payments, tax)?;
    Ok((tax - payments).max(Money::ZERO))
}

pub const RULES: &[Rule] = &[
    WAGES_WITHHELD,
    OTHER_WITHHELD,
    RETIREMENT_FORM_WITHHELD,
    UNEMPLOYMENT_WITHHELD,
    UNEMPLOYMENT_PAYER,
    UNEMPLOYMENT_PAYER_ID,
    TOTAL_WITHHELD,
    REFUND_APPLIED,
    ESTIMATED_PAYMENTS,
    EXTENSION_PAYMENT,
    EARNED_INCOME_CREDIT,
    TOTAL_REFUNDABLE_CREDITS,
    TOTAL_PAYMENTS,
    REFUND,
    AMOUNT_OWED,
];
