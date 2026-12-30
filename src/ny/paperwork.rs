//! Which other forms go with a New York return.

use super::needs;
use crate::engine::{Eval, List, Money, Return, Rule, rule};
use crate::facts::{State, W2s, retirement_forms, w2s};

#[rule(
    fact = needs::It2,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, lines 72 to 74, Forms W-2 and IT-2",
)]
fn needs_it2(forms: List<W2s, w2s::MedicareWages>) -> Eval<bool> {
    Ok(forms.count()? > 0)
}

#[rule(
    fact = needs::It1099r,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, lines 72 to 74, Form IT-1099-R",
)]
fn needs_it1099r(
    forms: List<
        retirement_forms::States,
        (
            retirement_forms::states::State,
            retirement_forms::states::Withheld,
        ),
    >,
) -> Eval<bool> {
    let withheld = forms
        .only(retirement_forms::states::State, |state| state == State::NY)
        .sum(retirement_forms::states::Withheld)?;
    Ok(withheld != Money::ZERO)
}

pub const RULES: &[Rule] = &[NEEDS_IT2, NEEDS_IT1099R];

#[cfg(test)]
mod tests;
