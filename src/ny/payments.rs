//! Total New York tax, payments, and the refund or amount owed.

use super::unhandled;
use super::unhandled::{WithheldOn1099s, Yonkers};
use super::{
    AmountOwed, CareCredits, ChildCredit, EarnedIncomeCredit, EstimatedPayments, Refund,
    RefundableCredits, StateWithheld, TaxAfterCredits, TotalLocalTax, TotalPayments, TotalStateTax,
    TotalTax, UseTax, city, retirement_form_state, w2_locality, w2_state,
};
use crate::engine::{Eval, In, List, Money, Return, RoundTo, Rounding, Rule, join, read_all, rule};
use crate::facts::w2s::{localities, states};
use crate::facts::{
    self, State, TaxPlace, UnemploymentForms, retirement_forms, unemployment_forms, w2s,
};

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
    mobility: In<unhandled::MobilityTax>,
) -> Eval<Money> {
    let (state, local, use_tax, _) = read_all!(state, local, use_tax, mobility)?;
    Ok(state + local + use_tax)
}

// The amounts on Forms IT-2 and IT-1099-R are already in whole dollars, and New York says to add up
// those. A 1099-G is attached as it is, so its cents are added first.
#[rule(
    fact = StateWithheld,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 72; Form IT-2 (back), \"Transfer the tax withheld amounts\"; Form IT-1099-R (back), \"Transfer the information\"",
)]
pub fn state_withheld(
    wages: List<w2s::States, (states::State, w2_state::Withheld)>,
    retirement: List<
        retirement_forms::States,
        (
            retirement_forms::states::State,
            retirement_form_state::Withheld,
        ),
    >,
    unemployment: List<
        UnemploymentForms,
        (unemployment_forms::State, unemployment_forms::StateWithheld),
    >,
) -> Eval<Money> {
    let new_york = |state| state == State::NY;
    let wages = wages
        .only(states::State, new_york)
        .sum(w2_state::Withheld)?;
    let retirement = retirement
        .only(retirement_forms::states::State, new_york)
        .sum(retirement_form_state::Withheld)?;
    let unemployment = unemployment
        .only(unemployment_forms::State, new_york)
        .sum(unemployment_forms::StateWithheld)?
        .round(RoundTo::Dollar, Rounding::HalfUp);
    Ok(wages + retirement + unemployment)
}

// Someone who isn't a city resident still gets back tax withheld by mistake.
#[rule(
    fact = city::Withheld,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 73; Form IT-2 (back), \"Transfer the tax withheld amounts\"",
)]
pub fn city_withheld(
    rows: List<w2s::Localities, (localities::Place, w2_locality::Withheld)>,
) -> Eval<Money> {
    rows.only(localities::Place, |place| place == TaxPlace::NewYorkCity)
        .sum(w2_locality::Withheld)
}

// The amount is only asked for once someone says that they paid something directly.
#[rule(
    fact = EstimatedPayments,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 75",
)]
fn estimated_payments(
    any: In<facts::MadeOtherPayments>,
    paid: In<facts::new_york::Payments>,
) -> Eval<Money> {
    if !any.get()? {
        return Ok(Money::ZERO);
    }
    Ok(paid.get()?.round(RoundTo::Dollar, Rounding::HalfUp))
}

// It looks at every line, so that everything missing is reported at once.
fn add_payments(lines: &[Eval<Money>]) -> Eval<Money> {
    let mut total = Ok(Money::ZERO);
    for line in lines {
        total = join(total, line.clone()).map(|(total, line)| total + line);
    }
    total
}

#[rule(
    fact = TotalPayments,
    scope = Return,
    years = 2023..=2024,
    cite = "Form IT-201, lines 63 to 76",
)]
#[expect(clippy::too_many_arguments, reason = "one for each line that is added")]
fn total_payments_v2023(
    state: In<StateWithheld>,
    city: In<city::Withheld>,
    school: In<city::SchoolCredit>,
    school_rate: In<city::SchoolCreditRateReduction>,
    credits: In<RefundableCredits>,
    child: In<ChildCredit>,
    earned_income: In<EarnedIncomeCredit>,
    city_earned_income: In<city::EarnedIncomeCredit>,
    estimated: In<EstimatedPayments>,
    interest: In<WithheldOn1099s>,
    care: In<CareCredits>,
) -> Eval<Money> {
    let before = add_payments(&[
        state.get(),
        city.get(),
        school.get(),
        school_rate.get(),
        credits.get(),
        child.get(),
        care.get(),
        earned_income.get(),
        city_earned_income.get(),
        estimated.get(),
    ]);
    join(before, interest.get()).map(|(total, _)| total)
}

#[rule(
    fact = TotalPayments,
    scope = Return,
    years = 2025..,
    cite = "Form IT-201, lines 63 to 76",
)]
#[expect(clippy::too_many_arguments, reason = "one for each line that is added")]
fn total_payments(
    state: In<StateWithheld>,
    city: In<city::Withheld>,
    school: In<city::SchoolCredit>,
    school_rate: In<city::SchoolCreditRateReduction>,
    credits: In<RefundableCredits>,
    child: In<ChildCredit>,
    earned_income: In<EarnedIncomeCredit>,
    city_earned_income: In<city::EarnedIncomeCredit>,
    estimated: In<EstimatedPayments>,
    elimination: In<city::TaxEliminationCredit>,
    interest: In<WithheldOn1099s>,
    care: In<CareCredits>,
) -> Eval<Money> {
    let before = add_payments(&[
        state.get(),
        city.get(),
        school.get(),
        school_rate.get(),
        credits.get(),
        child.get(),
        care.get(),
        earned_income.get(),
        city_earned_income.get(),
        estimated.get(),
        elimination.get(),
    ]);
    join(before, interest.get()).map(|(total, _)| total)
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
    ESTIMATED_PAYMENTS,
    CITY_WITHHELD,
    TOTAL_PAYMENTS_V2023,
    TOTAL_PAYMENTS,
    REFUND,
    AMOUNT_OWED,
];
