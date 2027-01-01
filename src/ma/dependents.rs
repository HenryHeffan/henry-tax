//! What Massachusetts gives for dependents. The federal rules decide who is one.

use super::numbers::{
    BornBeforeFor65, DependentExemption as ExemptionEach, FamilyCredit as CreditEach,
    FirstBirthYearUnder13,
};
use super::unhandled::{DependentDied, ReleasedChild, UnclearDisability};
use super::{
    DependentExemption, Dependents, FamilyCredit, FamilyCreditPeople, ReleasedAChild, dependent,
    found, needs,
};
use crate::engine::{
    Date, Dependent, Eval, In, List, Money, Param, Return, Rule, any_known, join, read_all, rule,
};
use crate::facts::dependent::{BirthDate, CannotCareForSelf};
use crate::facts::{FilingStatus, HasDependents};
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
    all: List<Dependent, us::dependent::Counts>,
    any: In<us::found::ListedDependents>,
    unusual: In<us::unhandled::Dependents>,
) -> Eval<u32> {
    if !any.get()? {
        return unusual.get().map(|_| 0);
    }
    let count = all.only(us::dependent::Counts, |yes| yes).count();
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

// Nobody is asked about a younger child, who gets the credit anyway. It only covers someone who mainly
// lives with the filer.
#[rule(
    fact = dependent::CountsAsDisabled,
    scope = Dependent,
    years = 2023..=2023,
    cite = "Form 1 Instructions, line 46 and Schedule DI; mass.gov, Massachusetts Child and Family \
            Tax Credit, Qualifying Individuals",
)]
fn counts_as_disabled_v2023(
    under_13: Param<FirstBirthYearUnder13>,
    born: In<BirthDate>,
    at_home: In<us::dependent::AtHome>,
    signed: In<us::dependent::ReleasedToOtherParent>,
    cannot: In<CannotCareForSelf>,
) -> Eval<bool> {
    let under_13 = under_13.get()?;
    Ok(u32::from(born.get()?.year()) < under_13
        && at_home.get()?
        && !signed.get()?
        && cannot.get()?)
}

// From 2024 it also covers such a child of a parent who lives somewhere else.
#[rule(
    fact = dependent::CountsAsDisabled,
    scope = Dependent,
    years = 2024..,
    cite = "Form 1 Instructions, line 46 and Schedule DI; mass.gov, Massachusetts Child and Family \
            Tax Credit, Qualifying Individuals",
)]
fn counts_as_disabled(
    under_13: Param<FirstBirthYearUnder13>,
    born: In<BirthDate>,
    at_home: In<us::dependent::AtHome>,
    signed: In<us::dependent::ReleasedToOtherParent>,
    released: In<us::dependent::ClaimedByRelease>,
    cannot: In<CannotCareForSelf>,
) -> Eval<bool> {
    let under_13 = under_13.get()?;
    Ok(u32::from(born.get()?.year()) < under_13
        && any_known([at_home.get(), released.get()])?
        && !signed.get()?
        && cannot.get()?)
}

// The instructions for line 46 only say that someone under 13 has to be a federal dependent, but elsewhere
// they ask for a dependent member of the household, and so does the law.
#[rule(
    fact = found::ReleasedChild,
    scope = Return,
    years = 2024..,
    cite = "Form 1 Instructions, line 46, and Child and Family Tax Credit; Massachusetts General Laws, \
            chapter 62, section 6(x)",
)]
fn released_child(
    under_13: Param<FirstBirthYearUnder13>,
    any: In<HasDependents>,
    all: List<Dependent, (us::dependent::ClaimedByRelease, BirthDate)>,
) -> Eval<bool> {
    let under_13 = under_13.get()?;
    if !any.get()? {
        return Ok(false);
    }
    all.only(us::dependent::ClaimedByRelease, |yes| yes)
        .any(BirthDate, |born| u32::from(born.year()) >= under_13)
}

// Until 2024 the law also gave the credit for anyone who counts for the federal credit for childcare, as such a
// child does for the parent they lived with, but the instructions ask for a dependent.
#[rule(
    fact = found::ReleasedChild,
    scope = Return,
    years = 2023..=2023,
    cite = "Form 1 Instructions, line 46; Massachusetts General Laws, chapter 62, section 6(x), before \
            chapter 206 of the Acts of 2024, sections 12 and 62; Internal Revenue Code section 21(e)(5)",
)]
fn released_child_v2023(
    under_13: Param<FirstBirthYearUnder13>,
    any: In<HasDependents>,
    claimed: List<Dependent, (us::dependent::ClaimedByRelease, BirthDate)>,
    signed: List<Dependent, (us::dependent::ReleasedToOtherParent, BirthDate)>,
    older: List<
        Dependent,
        (
            us::dependent::ReleasedToOtherParent,
            BirthDate,
            CannotCareForSelf,
        ),
    >,
) -> Eval<bool> {
    let under_13 = under_13.get()?;
    if !any.get()? {
        return Ok(false);
    }
    let young = |born: Date| u32::from(born.year()) >= under_13;
    any_known([
        claimed
            .only(us::dependent::ClaimedByRelease, |yes| yes)
            .any(BirthDate, young),
        signed
            .only(us::dependent::ReleasedToOtherParent, |yes| yes)
            .any(BirthDate, young),
        older
            .only(us::dependent::ReleasedToOtherParent, |yes| yes)
            .only(BirthDate, |born| !young(born))
            .any(CannotCareForSelf, |cannot| cannot),
    ])
}

// A dependent here is a child who lived with the filer for most of the year, of any age if they are disabled, or a
// relative. `UnclearDisability` stops the return for a relative who lives somewhere else. A child whom the other
// parent claims isn't a dependent.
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
    signed: In<us::dependent::ReleasedToOtherParent>,
    disabled: In<dependent::CountsAsDisabled>,
) -> Eval<bool> {
    let (under_13, before_for_65) = read_all!(under_13, before_for_65)?;
    let year = u32::from(born.get()?.year());
    Ok(!signed.get()? && (year >= under_13 || year < before_for_65 || disabled.get()?))
}

// The instructions for line 46 give the credit for any dependent who is 65 or disabled, but the ones
// about what is new say that the household must include them.
#[rule(
    fact = found::UnclearDisability,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 46, and Child and Family Tax Credit; Massachusetts General Laws, \
            chapter 62, section 6(x)",
)]
fn unclear_disability(
    before_for_65: Param<BornBeforeFor65>,
    any: In<HasDependents>,
    disabled: List<
        Dependent,
        (
            us::dependent::CountsAsDisabled,
            dependent::CountsForFamilyCredit,
        ),
    >,
    away: List<Dependent, (us::dependent::AtHome, BirthDate)>,
) -> Eval<bool> {
    let before_for_65 = before_for_65.get()?;
    if !any.get()? {
        return Ok(false);
    }
    any_known([
        // Nobody who gets the credit anyway is asked whether they are disabled.
        disabled
            .only(dependent::CountsForFamilyCredit, |counts| !counts)
            .any(us::dependent::CountsAsDisabled, |yes| yes),
        away.only(us::dependent::AtHome, |yes| !yes)
            .any(BirthDate, |born| u32::from(born.year()) < before_for_65),
    ])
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
    released: In<ReleasedChild>,
    all: List<Dependent, dependent::CountsForFamilyCredit>,
) -> Eval<u32> {
    if !any.get()? {
        return Ok(0);
    }
    let count = all
        .only(dependent::CountsForFamilyCredit, |yes| yes)
        .count();
    let (_, count) = join(
        join(dependents.get(), join(unclear.get(), released.get())),
        count,
    )?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

#[rule(
    fact = FamilyCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 46",
)]
fn family_credit(
    each: Param<CreditEach>,
    people: In<FamilyCreditPeople>,
    died: In<DependentDied>,
) -> Eval<Money> {
    let (each, people) = read_all!(each, people)?;
    // Nobody without the credit is asked.
    if people == 0 {
        return Ok(Money::ZERO);
    }
    died.get()?;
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

// It lists the dependents, and whoever makes the filer a head of household or counts for the earned income credit.
#[rule(
    fact = dependent::OnScheduleDi,
    scope = Dependent,
    years = 2023..,
    cite = "Form 1 Instructions, Head of Household, line 43 and Schedule DI",
)]
fn on_schedule_di(
    signed: In<us::dependent::ReleasedToOtherParent>,
    status: In<FilingStatus>,
    credit: In<dependent::CountsForEarnedIncomeCredit>,
) -> Eval<bool> {
    Ok(!signed.get()? || status.get()? == FilingStatus::HeadOfHousehold || credit.get()?)
}

#[rule(
    fact = needs::ScheduleDi,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Schedule DI",
)]
fn needs_schedule_di(
    any: In<us::found::ListedDependents>,
    unusual: In<us::unhandled::Dependents>,
    all: List<Dependent, dependent::OnScheduleDi>,
) -> Eval<bool> {
    if !any.get()? {
        return Ok(false);
    }
    let some = all.any(dependent::OnScheduleDi, |yes| yes);
    join(unusual.get(), some).map(|(_, some)| some)
}

#[rule(
    fact = ReleasedAChild,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Custodial Parent",
)]
fn released_a_child(
    any: In<us::found::ListedDependents>,
    status: In<FilingStatus>,
    all: List<Dependent, us::dependent::ReleasedToOtherParent>,
) -> Eval<bool> {
    if !any.get()? || status.get()? != FilingStatus::HeadOfHousehold {
        return Ok(false);
    }
    all.any(us::dependent::ReleasedToOtherParent, |signed| signed)
}

pub const RULES: &[Rule] = &[
    MANY_DEPENDENTS,
    DEPENDENTS,
    DEPENDENT_EXEMPTION,
    COUNTS_AS_DISABLED_V2023,
    COUNTS_AS_DISABLED,
    RELEASED_CHILD_V2023,
    RELEASED_CHILD,
    COUNTS_FOR_FAMILY_CREDIT,
    UNCLEAR_DISABILITY,
    FAMILY_CREDIT_PEOPLE,
    FAMILY_CREDIT,
    COUNTS_FOR_EARNED_INCOME_CREDIT,
    ON_SCHEDULE_DI,
    NEEDS_SCHEDULE_DI,
    RELEASED_A_CHILD,
];
