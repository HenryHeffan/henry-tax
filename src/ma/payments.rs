//! What was already paid, and the refund or amount owed.

use super::numbers::EarnedIncomeCreditRate;
use super::unhandled::{ManyDependents, OverpaidFamilyLeave, SeniorCredit};
use super::{
    AmountOwed, EarnedIncomeCredit, EstimatedPayments, ExtensionPayment, FamilyCredit,
    OtherWithheld, Refund, RefundApplied, TotalPayments, TotalRefundableCredits, TotalTax,
    TotalWithheld, WagesWithheld, dividend_form, interest_form, retirement_form_state,
    unemployment_form,
};
use crate::engine::{
    Eval, In, List, Money, Param, Return, RoundTo, Rounding, Rule, join, read_all, rule,
};
use crate::facts::{
    self, DividendForms, InterestForms, State, UnemploymentForms, dividend_forms, interest_forms,
    massachusetts, retirement_forms, unemployment_forms, w2s,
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
    years = 2023..=2024,
    cite = "Form 1 Instructions, line 38b, and Whole Dollar Method Required",
)]
fn other_withheld_v2023(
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
    interest: List<InterestForms, (interest_forms::StateWithheld, interest_forms::WithheldState)>,
    dividends: List<DividendForms, (dividend_forms::StateWithheld, dividend_forms::WithheldState)>,
) -> Eval<Money> {
    let retirement = retirement
        .only(retirement_forms::states::State, |state| state == State::MA)
        .sum(retirement_forms::states::Withheld);
    let unemployment = unemployment
        .only(unemployment_forms::State, |state| state == State::MA)
        .sum(unemployment_forms::StateWithheld);
    let interest = interest
        .only(interest_forms::StateWithheld, |amount| {
            amount != Money::ZERO
        })
        .only(interest_forms::WithheldState, |state| state == State::MA)
        .sum(interest_forms::StateWithheld);
    let dividends = dividends
        .only(dividend_forms::StateWithheld, |amount| {
            amount != Money::ZERO
        })
        .only(dividend_forms::WithheldState, |state| state == State::MA)
        .sum(dividend_forms::StateWithheld);
    let (older, investments) = join(join(retirement, unemployment), join(interest, dividends))?;
    Ok(dollars(older.0 + older.1 + investments.0 + investments.1))
}

// The schedule adds up its rows, which are in whole dollars.
#[rule(
    fact = OtherWithheld,
    scope = Return,
    years = 2025..,
    cite = "Schedule 62-WH (2025), Part 1, line 5; Form 1 Instructions, line 38b, \
            and Whole Dollar Method Required",
)]
fn other_withheld(
    retirement: List<
        retirement_forms::States,
        (
            retirement_forms::states::State,
            retirement_form_state::Withheld,
        ),
    >,
    unemployment: List<UnemploymentForms, unemployment_form::Withheld>,
    interest: List<InterestForms, interest_form::Withheld>,
    dividends: List<DividendForms, dividend_form::Withheld>,
) -> Eval<Money> {
    let retirement = retirement
        .only(retirement_forms::states::State, |state| state == State::MA)
        .sum(retirement_form_state::Withheld);
    let older = join(retirement, unemployment.sum(unemployment_form::Withheld));
    let investments = join(
        interest.sum(interest_form::Withheld),
        dividends.sum(dividend_form::Withheld),
    );
    let (older, investments) = join(older, investments)?;
    Ok(older.0 + older.1 + investments.0 + investments.1)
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
    fact = interest_form::Withheld,
    scope = InterestForms,
    years = 2025..,
    cite = "Schedule 62-WH (2025), Part 1, column c",
)]
fn interest_withheld(
    state: In<interest_forms::WithheldState>,
    amount: In<interest_forms::StateWithheld>,
) -> Eval<Money> {
    let amount = amount.get()?;
    if amount != Money::ZERO && state.get()? == State::MA {
        Ok(dollars(amount))
    } else {
        Ok(Money::ZERO)
    }
}

#[rule(
    fact = interest_form::Payer,
    scope = InterestForms,
    years = 2025..,
    cite = "Schedule 62-WH (2025), Part 1, column a",
)]
fn interest_payer(
    withheld: In<interest_form::Withheld>,
    answer: In<interest_forms::Payer>,
) -> Eval<String> {
    if withheld.get()? == Money::ZERO {
        Ok(String::new())
    } else {
        answer.get()
    }
}

#[rule(
    fact = interest_form::PayerId,
    scope = InterestForms,
    years = 2025..,
    cite = "Schedule 62-WH (2025), Part 1, column b",
)]
fn interest_payer_id(
    withheld: In<interest_form::Withheld>,
    answer: In<interest_forms::PayerId>,
) -> Eval<String> {
    if withheld.get()? == Money::ZERO {
        Ok(String::new())
    } else {
        answer.get()
    }
}

#[rule(
    fact = dividend_form::Withheld,
    scope = DividendForms,
    years = 2025..,
    cite = "Schedule 62-WH (2025), Part 1, column c",
)]
fn dividend_withheld(
    state: In<dividend_forms::WithheldState>,
    amount: In<dividend_forms::StateWithheld>,
) -> Eval<Money> {
    let amount = amount.get()?;
    if amount != Money::ZERO && state.get()? == State::MA {
        Ok(dollars(amount))
    } else {
        Ok(Money::ZERO)
    }
}

#[rule(
    fact = dividend_form::Payer,
    scope = DividendForms,
    years = 2025..,
    cite = "Schedule 62-WH (2025), Part 1, column a",
)]
fn dividend_payer(
    withheld: In<dividend_form::Withheld>,
    answer: In<dividend_forms::Payer>,
) -> Eval<String> {
    if withheld.get()? == Money::ZERO {
        Ok(String::new())
    } else {
        answer.get()
    }
}

#[rule(
    fact = dividend_form::PayerId,
    scope = DividendForms,
    years = 2025..,
    cite = "Schedule 62-WH (2025), Part 1, column b",
)]
fn dividend_payer_id(
    withheld: In<dividend_form::Withheld>,
    answer: In<dividend_forms::PayerId>,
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
fn total_withheld(wages: In<WagesWithheld>, other: In<OtherWithheld>) -> Eval<Money> {
    let (wages, other) = read_all!(wages, other)?;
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
    OTHER_WITHHELD_V2023,
    OTHER_WITHHELD,
    RETIREMENT_FORM_WITHHELD,
    UNEMPLOYMENT_WITHHELD,
    UNEMPLOYMENT_PAYER,
    UNEMPLOYMENT_PAYER_ID,
    INTEREST_WITHHELD,
    INTEREST_PAYER,
    INTEREST_PAYER_ID,
    DIVIDEND_WITHHELD,
    DIVIDEND_PAYER,
    DIVIDEND_PAYER_ID,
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
