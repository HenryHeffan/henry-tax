//! The state and city earned income credits, which are parts of the federal one (Form IT-215).

use super::numbers::{CityEarnedIncomeCredit, EarnedIncomeCreditRate};
use super::{
    Agi, EarnedIncomeCredit, EarnedIncomeCreditBeforeHouseholdCredit, HouseholdCredit,
    HouseholdCreditAlreadyUsed, IncomeTax, city,
};
use crate::engine::{
    Eval, In, Money, Param, Rate, Return, RoundTo, Rounding, Rule, read_all, rule,
};
use crate::us;

#[rule(
    fact = EarnedIncomeCreditBeforeHouseholdCredit,
    scope = Return,
    years = 2023..,
    cite = "Form IT-215, lines 10 to 12",
)]
fn before_household_credit(
    rate: Param<EarnedIncomeCreditRate>,
    federal: In<us::EarnedIncomeCredit>,
) -> Eval<Money> {
    let (rate, federal) = read_all!(rate, federal)?;
    Ok((federal * rate).round(RoundTo::Dollar, Rounding::HalfUp))
}

// What Worksheet B would take off the tax stops the return.
#[rule(
    fact = HouseholdCreditAlreadyUsed,
    scope = Return,
    years = 2023..,
    cite = "Form IT-215, lines 13 to 15, and Worksheet B",
)]
fn household_credit_already_used(
    tax: In<IncomeTax>,
    household: In<HouseholdCredit>,
) -> Eval<Money> {
    let (tax, household) = read_all!(tax, household)?;
    Ok(tax.min(household))
}

#[rule(
    fact = EarnedIncomeCredit,
    scope = Return,
    years = 2023..,
    cite = "Form IT-215, line 16; Form IT-201, line 65",
)]
fn earned_income_credit(
    before: In<EarnedIncomeCreditBeforeHouseholdCredit>,
    used: In<HouseholdCreditAlreadyUsed>,
) -> Eval<Money> {
    let before = before.get()?;
    if before == Money::ZERO {
        return Ok(Money::ZERO);
    }
    Ok((before - used.get()?).max(Money::ZERO))
}

#[rule(
    fact = city::EarnedIncomeCredit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-215, NYC EIC rate worksheet and Worksheet C; Form IT-201, line 70",
)]
fn city_earned_income_credit(
    for_each_hundred: Param<CityEarnedIncomeCredit>,
    federal: In<us::EarnedIncomeCredit>,
    resident: In<city::Resident>,
    agi: In<Agi>,
) -> Eval<Money> {
    let federal = federal.get()?;
    if federal == Money::ZERO || !resident.get()? {
        return Ok(Money::ZERO);
    }
    // A whole number of cents for each $100 is a rate with four decimal places.
    let cents = for_each_hundred
        .get()?
        .at(agi.get()?)
        .round(RoundTo::Cent, Rounding::HalfUp);
    let rate = Rate::ratio(cents, Money::dollars(100), 4, Rounding::HalfUp).unwrap_or(Rate::ZERO);
    Ok((federal * rate).round(RoundTo::Dollar, Rounding::HalfUp))
}

pub const RULES: &[Rule] = &[
    BEFORE_HOUSEHOLD_CREDIT,
    HOUSEHOLD_CREDIT_ALREADY_USED,
    EARNED_INCOME_CREDIT,
    CITY_EARNED_INCOME_CREDIT,
];

#[cfg(test)]
mod tests;
