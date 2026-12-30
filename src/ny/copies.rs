//! The amounts on New York's copies of Forms W-2 and 1099-R, which are in whole dollars.
//!
//! New York says to add up these amounts for the tax withheld. Every other line of a return adds the
//! cents first.

use super::{
    retirement_form, retirement_form_state, w2, w2_coded, w2_locality, w2_other, w2_state,
};
use crate::engine::{Eval, In, Money, RoundTo, Rounding, Rule, rule};
use crate::facts::{RetirementForms, W2s, retirement_forms, w2s};

fn dollars(amount: Money) -> Money {
    amount.round(RoundTo::Dollar, Rounding::HalfUp)
}

#[rule(
    fact = w2::Wages,
    scope = W2s,
    years = 2023..,
    cite = "Form IT-2 (back), \"Entering whole dollar amounts\", box 1",
)]
fn w2_wages(amount: In<w2s::Wages>) -> Eval<Money> {
    amount.get().map(dollars)
}

#[rule(
    fact = w2_coded::Amount,
    scope = w2s::Coded,
    years = 2023..,
    cite = "Form IT-2 (back), \"Entering whole dollar amounts\", boxes 12a to 12d",
)]
fn coded_amount(amount: In<w2s::coded::Amount>) -> Eval<Money> {
    amount.get().map(dollars)
}

#[rule(
    fact = w2_other::Amount,
    scope = w2s::Other,
    years = 2023..,
    cite = "Form IT-2 (back), \"Entering whole dollar amounts\", boxes 14a to 14d",
)]
fn other_amount(amount: In<w2s::other::Amount>) -> Eval<Money> {
    amount.get().map(dollars)
}

#[rule(
    fact = w2_state::Wages,
    scope = w2s::States,
    years = 2023..,
    cite = "Form IT-2 (back), \"Entering whole dollar amounts\", boxes 16a and 16b",
)]
fn state_wages(amount: In<w2s::states::Wages>) -> Eval<Money> {
    amount.get().map(dollars)
}

#[rule(
    fact = w2_state::Withheld,
    scope = w2s::States,
    years = 2023..,
    cite = "Form IT-2 (back), \"Entering whole dollar amounts\", boxes 17a and 17b",
)]
fn state_withheld(amount: In<w2s::states::Withheld>) -> Eval<Money> {
    amount.get().map(dollars)
}

#[rule(
    fact = w2_locality::Wages,
    scope = w2s::Localities,
    years = 2023..,
    cite = "Form IT-2 (back), \"Entering whole dollar amounts\", box 18",
)]
fn local_wages(amount: In<w2s::localities::Wages>) -> Eval<Money> {
    amount.get().map(dollars)
}

#[rule(
    fact = w2_locality::Withheld,
    scope = w2s::Localities,
    years = 2023..,
    cite = "Form IT-2 (back), \"Entering whole dollar amounts\", box 19",
)]
fn local_withheld(amount: In<w2s::localities::Withheld>) -> Eval<Money> {
    amount.get().map(dollars)
}

#[rule(
    fact = retirement_form::Gross,
    scope = RetirementForms,
    years = 2023..,
    cite = "Form IT-1099-R (back), \"Entering whole dollar amounts\", box 1",
)]
fn retirement_gross(amount: In<retirement_forms::Gross>) -> Eval<Money> {
    amount.get().map(dollars)
}

#[rule(
    fact = retirement_form::Taxable,
    scope = RetirementForms,
    years = 2023..,
    cite = "Form IT-1099-R (back), \"Entering whole dollar amounts\", box 2a",
)]
fn retirement_taxable(amount: In<retirement_forms::Taxable>) -> Eval<Money> {
    amount.get().map(dollars)
}

#[rule(
    fact = retirement_form_state::Withheld,
    scope = retirement_forms::States,
    years = 2023..,
    cite = "Form IT-1099-R (back), \"Entering whole dollar amounts\", box 14",
)]
fn retirement_state_withheld(amount: In<retirement_forms::states::Withheld>) -> Eval<Money> {
    amount.get().map(dollars)
}

#[rule(
    fact = retirement_form::EmployeeContributions,
    scope = RetirementForms,
    years = 2023..,
    cite = "Form IT-1099-R (back), \"Entering whole dollar amounts\", box 9b",
)]
fn retirement_contributions(amount: In<retirement_forms::EmployeeContributions>) -> Eval<Money> {
    amount.get().map(dollars)
}

#[rule(
    fact = retirement_form_state::Distribution,
    scope = retirement_forms::States,
    years = 2023..,
    cite = "Form IT-1099-R (back), \"Entering whole dollar amounts\", box 16",
)]
fn retirement_state_distribution(
    amount: In<retirement_forms::states::Distribution>,
) -> Eval<Money> {
    amount.get().map(dollars)
}

pub const RULES: &[Rule] = &[
    W2_WAGES,
    CODED_AMOUNT,
    OTHER_AMOUNT,
    STATE_WAGES,
    STATE_WITHHELD,
    LOCAL_WAGES,
    LOCAL_WITHHELD,
    RETIREMENT_GROSS,
    RETIREMENT_TAXABLE,
    RETIREMENT_STATE_WITHHELD,
    RETIREMENT_CONTRIBUTIONS,
    RETIREMENT_STATE_DISTRIBUTION,
];

#[cfg(test)]
mod tests;
