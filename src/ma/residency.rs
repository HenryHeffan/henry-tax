//! Who was a resident of Massachusetts. Every other rule asks here.

use super::{found, person};
use crate::engine::{Eval, In, List, Person, Return, Rule, rule};
use crate::facts::HomeState;
use crate::facts::person::HomeState as Home;

// The only rule that reads the answer about where each person lived.
#[rule(
    fact = person::FullYearResident,
    scope = Person,
    years = 2023..,
    cite = "Form 1 Instructions, Am I a Resident, Nonresident, or Part-Year Resident?",
)]
fn full_year_resident(home: In<Home>) -> Eval<bool> {
    Ok(home.get()? == HomeState::MA)
}

#[rule(
    fact = found::NotResidentAllYear,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Am I a Resident, Nonresident, or Part-Year Resident?",
)]
fn not_resident_all_year(people: List<Person, person::FullYearResident>) -> Eval<bool> {
    people.any(person::FullYearResident, |yes| !yes)
}

pub const RULES: &[Rule] = &[FULL_YEAR_RESIDENT, NOT_RESIDENT_ALL_YEAR];
