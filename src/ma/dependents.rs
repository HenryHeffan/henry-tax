//! What Massachusetts gives for dependents. The federal rules decide who is one.

use super::numbers::{
    BornBeforeFor65, DependentExemption as ExemptionEach, FamilyCredit as CreditEach,
    FirstBirthYearUnder13,
};
use super::unhandled::UnclearDisability;
use super::{
    DependentExemption, Dependents, FamilyCredit, FamilyCreditPeople, dependent, found, needs,
};
use crate::engine::{Dependent, Eval, In, List, Money, Param, Return, Rule, join, read_all, rule};
use crate::facts::HasDependents;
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
) -> Eval<u32> {
    if !any.get()? {
        return unusual.get().map(|_| 0);
    }
    let count = all.only(us::dependent::Supported, |yes| yes).count();
    let (_, count) = join(unusual.get(), count)?;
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

// A dependent here is always the filer's own child who lived with them all year. A disabled child can
// be any age, even 65.
#[rule(
    fact = dependent::CountsForFamilyCredit,
    scope = Dependent,
    years = 2023..,
    cite = "Form 1 Instructions, line 46; mass.gov, Massachusetts Child and Family Tax Credit, \
            Qualifying Individuals",
)]
fn counts_for_family_credit(
    under_13: Param<FirstBirthYearUnder13>,
    before_for_65: Param<BornBeforeFor65>,
    born: In<BirthDate>,
    disabled: In<dependent::CountsAsDisabled>,
) -> Eval<bool> {
    let (under_13, before_for_65) = read_all!(under_13, before_for_65)?;
    let year = u32::from(born.get()?.year());
    Ok(year >= under_13 || year < before_for_65 || disabled.get()?)
}

#[rule(
    fact = found::UnclearDisability,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 46; Massachusetts General Laws, chapter 62, section 6(x)",
)]
fn unclear_disability(
    any: In<HasDependents>,
    all: List<
        Dependent,
        (
            us::dependent::CountsAsDisabled,
            dependent::CountsForFamilyCredit,
        ),
    >,
) -> Eval<bool> {
    if !any.get()? {
        return Ok(false);
    }
    all.only(us::dependent::CountsAsDisabled, |yes| yes)
        .any(dependent::CountsForFamilyCredit, |counts| !counts)
}

// It looks at each child even before the dependents are settled, so that all the questions about a
// child come together.
#[rule(
    fact = FamilyCreditPeople,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 46",
)]
fn family_credit_people(
    any: In<HasDependents>,
    dependents: In<Dependents>,
    unclear: In<UnclearDisability>,
    all: List<Dependent, dependent::CountsForFamilyCredit>,
) -> Eval<u32> {
    if !any.get()? {
        return Ok(0);
    }
    let count = all
        .only(dependent::CountsForFamilyCredit, |yes| yes)
        .count();
    let (_, count) = join(join(dependents.get(), unclear.get()), count)?;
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
    UNCLEAR_DISABILITY,
    FAMILY_CREDIT_PEOPLE,
    FAMILY_CREDIT,
    COUNTS_FOR_EARNED_INCOME_CREDIT,
    NEEDS_SCHEDULE_DI,
];
