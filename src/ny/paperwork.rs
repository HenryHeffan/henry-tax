//! Which other forms go with a New York return, and what only the form asks.

use super::{ChildCredit, DaysInCity, EarnedIncomeCredit, HasCityLivingQuarters, city, needs};
use crate::engine::{Eval, In, List, Money, Person, Return, Rule, read_all, rule};
use crate::facts::{CityResidence, State, W2s, new_york_person, retirement_forms, w2s};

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
    fact = needs::It213,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 63; Instructions for Form IT-213, How to claim the credit",
)]
fn needs_it213(credit: In<ChildCredit>) -> Eval<bool> {
    Ok(credit.get()? != Money::ZERO)
}

#[rule(
    fact = needs::It215,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-215, How to claim the credit",
)]
fn needs_it215(state: In<EarnedIncomeCredit>, in_city: In<city::EarnedIncomeCredit>) -> Eval<bool> {
    let (state, in_city) = read_all!(state, in_city)?;
    Ok(state != Money::ZERO || in_city != Money::ZERO)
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

// A resident of the city all year leaves this out, and we stop for one of only part of the year.
#[rule(
    fact = HasCityLivingQuarters,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, Item E",
)]
fn has_city_living_quarters(
    people: List<
        Person,
        (
            new_york_person::CityResidence,
            new_york_person::HasCityLivingQuarters,
        ),
    >,
) -> Eval<bool> {
    people
        .only(new_york_person::CityResidence, |city| {
            city == CityResidence::No
        })
        .any(new_york_person::HasCityLivingQuarters, |yes| yes)
}

// "If you are married filing jointly and both spouses spent days in New York City, enter the higher
// number of days." Only one of them needs to have had living quarters.
#[rule(
    fact = DaysInCity,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, Item E",
)]
fn days_in_city(
    quarters: In<HasCityLivingQuarters>,
    people: List<Person, new_york_person::DaysInCity>,
) -> Eval<u32> {
    if !quarters.get()? {
        return Ok(0);
    }
    Ok(people.largest(new_york_person::DaysInCity)?.unwrap_or(0))
}

pub const RULES: &[Rule] = &[
    NEEDS_IT2,
    NEEDS_IT213,
    NEEDS_IT215,
    NEEDS_IT1099R,
    HAS_CITY_LIVING_QUARTERS,
    DAYS_IN_CITY,
];

#[cfg(test)]
mod tests;
