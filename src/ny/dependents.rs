//! The dependents on a New York return. The federal rules decide who is one.

use super::numbers::DependentExemption as ExemptionEach;
use super::{DependentExemption, Dependents, FamilySize};
use crate::engine::{
    Dependent, Eval, In, List, Money, Param, Person, Return, Rule, join, read_all, rule,
};
use crate::facts::HasDependents;
use crate::facts::person::BirthDate;
use crate::us;

#[rule(
    fact = Dependents,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, item H",
)]
fn dependents(
    any: In<HasDependents>,
    unusual: In<us::unhandled::Dependents>,
    all: List<Dependent, us::dependent::Supported>,
) -> Eval<u32> {
    if !any.get()? {
        return Ok(0);
    }
    let count = all.only(us::dependent::Supported, |yes| yes).count();
    let (_, count) = join(unusual.get(), count)?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

#[rule(
    fact = DependentExemption,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 36",
)]
fn dependent_exemption(each: Param<ExemptionEach>, people: In<Dependents>) -> Eval<Money> {
    let (each, people) = read_all!(each, people)?;
    Ok(each.times(people))
}

#[rule(
    fact = FamilySize,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 40, household credit table 2",
)]
fn family_size(people: List<Person, BirthDate>, dependents: In<Dependents>) -> Eval<u32> {
    let (people, dependents) = join(people.count(), dependents.get())?;
    Ok(u32::try_from(people)
        .unwrap_or(u32::MAX)
        .saturating_add(dependents))
}

pub const RULES: &[Rule] = &[DEPENDENTS, DEPENDENT_EXEMPTION, FAMILY_SIZE];
