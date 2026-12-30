//! Who was a resident of Massachusetts. Every other rule asks here.

use super::{found, person};
use crate::engine::{Eval, In, List, Person, Return, Rule, rule};
use crate::facts::massachusetts_person::ResidentAllYear;

// The only rule that reads an answer about residency. Its input becomes the shared question about
// where each person lived, once there is one.
#[rule(
    fact = person::FullYearResident,
    scope = Person,
    years = 2023..,
    cite = "Form 1 Instructions, Am I a Resident, Nonresident, or Part-Year Resident?",
)]
fn full_year_resident(answer: In<ResidentAllYear>) -> Eval<bool> {
    answer.get()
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
