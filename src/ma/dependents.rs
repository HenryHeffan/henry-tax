//! What Massachusetts gives for dependents. The federal rules decide who is one.

use super::numbers::{
    DependentExemption as ExemptionEach, FamilyCredit as CreditEach, FirstBirthYearUnder13,
};
use super::unhandled::ManyDependents;
use super::{
    DependentExemption, Dependents, FamilyCredit, FamilyCreditPeople, dependent, found, needs,
};
use crate::engine::{Dependent, Eval, In, List, Money, Param, Return, Rule, join, read_all, rule};
use crate::facts::dependent::{BirthDate, CannotCareForSelf};
use crate::us;

#[rule(
    fact = found::ManyDependents,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Schedule DI",
)]
fn many_dependents(
    any: In<us::found::ListedDependents>,
    all: List<Dependent, BirthDate>,
) -> Eval<bool> {
    Ok(any.get()? && all.count()? > 10)
}

// Everyone on the federal return counts, and nobody else.
#[rule(
    fact = Dependents,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 2b",
)]
fn dependents(
    all: List<Dependent, us::dependent::Supported>,
    any: In<us::found::ListedDependents>,
    unusual: In<us::unhandled::Dependents>,
    many: In<ManyDependents>,
) -> Eval<u32> {
    if !any.get()? {
        return unusual.get().map(|_| 0);
    }
    let count = all.only(us::dependent::Supported, |yes| yes).count();
    let (_, count) = join(join(unusual.get(), many.get()), count)?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

#[rule(
    fact = DependentExemption,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 2b",
)]
fn dependent_exemption(each: Param<ExemptionEach>, people: In<Dependents>) -> Eval<Money> {
    let (each, people) = read_all!(each, people)?;
    Ok(each.times(people))
}

// Nobody is asked about a younger child, who gets the credit anyway.
#[rule(
    fact = dependent::CountsAsDisabled,
    scope = Dependent,
    years = 2023..,
    cite = "Form 1 Instructions, line 46 and Schedule DI; mass.gov, Massachusetts Child and Family \
            Tax Credit, Qualifying Individuals",
)]
fn counts_as_disabled(
    under_13: Param<FirstBirthYearUnder13>,
    born: In<BirthDate>,
    cannot: In<CannotCareForSelf>,
) -> Eval<bool> {
    let under_13 = under_13.get()?;
    Ok(u32::from(born.get()?.year()) < under_13 && cannot.get()?)
}

// A dependent here is always the filer's own child who lived with them all year. None is 65.
#[rule(
    fact = dependent::CountsForFamilyCredit,
    scope = Dependent,
    years = 2023..,
    cite = "Form 1 Instructions, line 46; mass.gov, Massachusetts Child and Family Tax Credit, \
            Qualifying Individuals",
)]
fn counts_for_family_credit(
    under_13: Param<FirstBirthYearUnder13>,
    born: In<BirthDate>,
    disabled: In<dependent::CountsAsDisabled>,
) -> Eval<bool> {
    let under_13 = under_13.get()?;
    Ok(u32::from(born.get()?.year()) >= under_13 || disabled.get()?)
}

#[rule(
    fact = FamilyCreditPeople,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 46",
)]
fn family_credit_people(
    dependents: In<Dependents>,
    all: List<Dependent, dependent::CountsForFamilyCredit>,
) -> Eval<u32> {
    if dependents.get()? == 0 {
        return Ok(0);
    }
    let count = all
        .only(dependent::CountsForFamilyCredit, |yes| yes)
        .count()?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

#[rule(
    fact = FamilyCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 46",
)]
fn family_credit(each: Param<CreditEach>, people: In<FamilyCreditPeople>) -> Eval<Money> {
    let (each, people) = read_all!(each, people)?;
    Ok(each.times(people))
}

// Schedule DI asks it for each child. Without the credit, nobody counts for it.
#[rule(
    fact = dependent::CountsForEarnedIncomeCredit,
    scope = Dependent,
    years = 2023..,
    cite = "Form 1 Instructions, Schedule DI",
)]
fn counts_for_earned_income_credit(
    credit: In<us::EarnedIncomeCredit>,
    counts: In<us::dependent::CountsForEarnedIncomeCredit>,
) -> Eval<bool> {
    Ok(credit.get()? != Money::ZERO && counts.get()?)
}

#[rule(
    fact = needs::ScheduleDi,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Schedule DI",
)]
fn needs_schedule_di(people: In<Dependents>) -> Eval<bool> {
    Ok(people.get()? > 0)
}

pub const RULES: &[Rule] = &[
    MANY_DEPENDENTS,
    DEPENDENTS,
    DEPENDENT_EXEMPTION,
    COUNTS_AS_DISABLED,
    COUNTS_FOR_FAMILY_CREDIT,
    FAMILY_CREDIT_PEOPLE,
    FAMILY_CREDIT,
    COUNTS_FOR_EARNED_INCOME_CREDIT,
    NEEDS_SCHEDULE_DI,
];
