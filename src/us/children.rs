//! The child tax credit, the credit for other dependents and the part that can be refunded, in the
//! order of Schedule 8812.
//!
//! A child, grandchild, niece, nephew, brother or sister who lived with them for most of the year is supported, and so
//! are some relatives.
//! `UnusualDependent` finds the rest, and the return stops.

use std::num::NonZeroU32;

use super::found::{
    ChildCreditsRefused, ChildrenWithLowIncome, HeadByDependent, KeptUpAHome, ListedChildren,
    ListedDependents, SingleWithChildren, UnusualDependent,
};
use super::numbers::SelfEmploymentDeductionRate;
use super::numbers::{
    ChildCount, ChildCreditsPhaseOutRate, ChildCreditsPhaseOutStart, ChildTaxCredit,
    CreditForOtherDependents, EarnedIncomeCreditLimit, EarnedIncomeCreditLimitJoint,
    FirstBirthYearUnder17, FirstBirthYearUnder18, FirstBirthYearUnder19, FirstBirthYearUnder24,
    LastBirthYear, RefundableChildTaxCredit, RefundableChildTaxCreditIncomeFloor,
    RefundableChildTaxCreditRate, RelativeIncomeLimit,
};
use super::{
    AdditionalMedicareTaxOnSelfEmployment, AdditionalMedicareTaxOnWages,
    AdditionalMedicareWithheld, Agi, AgiOverChildCreditsLimit, CareCredit, ChildCredits,
    ChildCreditsAfterIncome, ChildCreditsAgiLimit, ChildCreditsNotUsed, ChildCreditsReduction,
    ChildrenForTaxCredit, CreditsAgainstPayrollTax, EarnedIncome, EarnedIncomeCredit,
    EducationCredits, EnoughWagesForChildTaxCredit, ExcessSocialSecurityCredit, ForeignTaxCredit,
    FullChildCredits, FullChildTaxCredit, FullCreditForOtherDependents, HalfSelfEmploymentTax,
    HasThreeChildrenForTaxCredit, MissesNumberForChildTaxCredit, MostRefundableChildTaxCredit,
    NonrefundableCredits, OtherDependents, OverFourDependents, PayrollTax, PayrollTaxCounts,
    PayrollTaxOnWages, PayrollTaxOverCredits, RefundableChildTaxCreditForIncome,
    RefundableChildTaxCreditForWages, RefundableChildTaxCreditLeft, RefundedChildTaxCredit,
    SavingsCredit, TaxBeforeCredits, TaxForChildCredits, WagesForChildTaxCredit, dependent,
    unhandled,
};
use crate::engine::{
    Dependent, Eval, In, List, Money, Param, Person, Return, RoundTo, Rounding, Rule, all_known,
    any_known, join, read_all, rule,
};
use crate::facts::dependent::{
    BirthDate, Disabled, FullTimeStudent, GrossIncome, KeptUpTheirHome, LivedWithYouAllYear,
    LivedWithYouMostOfYear, OnlySignedRelease, OtherParentReleased, OverHalfOfSupport,
    RelativeWithMoreIncome, Special, SpecialRelative, SpecialReleased, SsnValidForWork,
};
use crate::facts::{self, FilingStatus, HasDependents, Relationship, W2s, person, w2s};

fn times(amount: Money, count: u32) -> Money {
    (0..count)
        .map(|_| amount)
        .fold(Money::ZERO, |sum, one| sum + one)
}

const THOUSAND: RoundTo = RoundTo::Dollars(NonZeroU32::MIN.saturating_add(999));

// The questions about school and disability are only for children who need them.
//
// The form for 2025 also has a box for a disabled child of any age. We leave it blank for a child who
// qualifies without it, because it changes no tax and every parent would have to be asked.
#[rule(
    fact = dependent::StudentUnder24,
    scope = Dependent,
    years = 2023..,
    cite = "Instructions for Form 1040, Who Qualifies as Your Dependent, Step 1",
)]
fn student_under_24(
    under_19: Param<FirstBirthYearUnder19>,
    under_24: Param<FirstBirthYearUnder24>,
    born: In<BirthDate>,
    student: In<FullTimeStudent>,
) -> Eval<bool> {
    let (under_19, under_24) = read_all!(under_19, under_24)?;
    let year = u32::from(born.get()?.year());
    Ok(year < under_19 && year >= under_24 && student.get()?)
}

#[rule(
    fact = dependent::CountsAsDisabled,
    scope = Dependent,
    years = 2023..,
    cite = "Instructions for Form 1040, Who Qualifies as Your Dependent, Step 1",
)]
fn counts_as_disabled(
    under_19: Param<FirstBirthYearUnder19>,
    born: In<BirthDate>,
    student: In<dependent::StudentUnder24>,
    disabled: In<Disabled>,
) -> Eval<bool> {
    let under_19 = under_19.get()?;
    Ok(u32::from(born.get()?.year()) < under_19 && !student.get()? && disabled.get()?)
}

#[rule(
    fact = dependent::RightAge,
    scope = Dependent,
    years = 2023..,
    cite = "Instructions for Form 1040, Who Qualifies as Your Dependent, Step 1",
)]
fn right_age(
    under_19: Param<FirstBirthYearUnder19>,
    last: Param<LastBirthYear>,
    born: In<BirthDate>,
    student: In<dependent::StudentUnder24>,
    disabled: In<dependent::CountsAsDisabled>,
) -> Eval<bool> {
    let (under_19, last) = read_all!(under_19, last)?;
    let year = u32::from(born.get()?.year());
    if year > last {
        return Ok(false);
    }
    Ok(year >= under_19 || student.get()? || disabled.get()?)
}

/// Whether a child lived there for long enough. Nobody is asked about half of the year if they were there
/// for all of it.
fn lived_there(all_year: In<LivedWithYouAllYear>, most: In<LivedWithYouMostOfYear>) -> Eval<bool> {
    Ok(all_year.get()? || most.get()?)
}

// A parent comes before anyone else, and `Special` finds one. If no parent can claim a child, the person with
// the highest income can. A stepparent or foster parent doesn't count as a parent, but on a joint return the
// spouse is the parent of a stepchild.
#[rule(
    fact = dependent::Supported,
    scope = Dependent,
    years = 2023..,
    cite = "Instructions for Form 1040, Who Qualifies as Your Dependent, Steps 1 to 3, and Qualifying \
            child of more than one person",
)]
#[expect(clippy::too_many_arguments, reason = "one for each condition")]
fn supported(
    relationship: In<Relationship>,
    all_year: In<LivedWithYouAllYear>,
    most: In<LivedWithYouMostOfYear>,
    special: In<Special>,
    status: In<FilingStatus>,
    relative: In<RelativeWithMoreIncome>,
    age: In<dependent::RightAge>,
    signed: In<dependent::ReleasedToOtherParent>,
) -> Eval<bool> {
    use Relationship::{
        Brother, Daughter, FosterChild, Grandchild, Grandparent, Nephew, Niece, Other, Parent,
        ParentInLaw, Sister, Son, Stepdaughter, Stepson,
    };
    all_known([
        relationship.get().and_then(|kind| match kind {
            Son | Daughter => Ok(true),
            Stepson | Stepdaughter => {
                let joint = status.get()? == FilingStatus::MarriedJoint;
                Ok(joint || !relative.get()?)
            }
            FosterChild | Grandchild | Niece | Nephew | Brother | Sister => {
                relative.get().map(|other| !other)
            }
            Parent | ParentInLaw | Grandparent | Other => Ok(false),
        }),
        lived_there(all_year, most),
        any_known([special.get().map(|special| !special), signed.get()]),
        age.get(),
    ])
}

/// Whether the filer is a parent of this child. On a joint return, the spouse is the parent of a stepchild.
fn is_parent(relationship: In<Relationship>, status: In<FilingStatus>) -> Eval<bool> {
    use Relationship::{Daughter, Son, Stepdaughter, Stepson};
    Ok(match relationship.get()? {
        Son | Daughter => true,
        Stepson | Stepdaughter => status.get()? == FilingStatus::MarriedJoint,
        _ => false,
    })
}

// They only get the child tax credit or the credit for other dependents, and the dependent. They can't be a
// head of household, or get the earned income credit or the credit for childcare, for this child.
//
// Someone who is emancipated under state law, usually at 18, lives with neither parent, so it stops applying
// if that was for half of the year or more. We don't know each state's law, so we stop for anyone of 18.
#[rule(
    fact = dependent::ClaimedByRelease,
    scope = Dependent,
    years = 2023..,
    cite = "Publication 501, Children of divorced or separated parents (or parents who live apart)",
)]
#[expect(clippy::too_many_arguments, reason = "one for each condition")]
fn claimed_by_release(
    under_18: Param<FirstBirthYearUnder18>,
    relationship: In<Relationship>,
    all_year: In<LivedWithYouAllYear>,
    most: In<LivedWithYouMostOfYear>,
    status: In<FilingStatus>,
    born: In<BirthDate>,
    age: In<dependent::RightAge>,
    released: In<OtherParentReleased>,
    special: In<SpecialReleased>,
) -> Eval<bool> {
    let parent = is_parent(relationship, status)?;
    // The age comes first, because a grown child is a relative, who isn't asked about the whole year.
    let under_18 = under_18.get()?;
    let young = u32::from(born.get()?.year()) >= under_18 && age.get()?;
    if !parent || !young || lived_there(all_year, most)? || !released.get()? {
        return Ok(false);
    }
    special.get().map(|special| !special)
}

// The parent who signed can't claim the child as a dependent, or for the child tax credit or the credit for other
// dependents. They can still be a head of household, and get the earned income credit and the credit for
// childcare. As above, we stop for anyone of 18.
#[rule(
    fact = dependent::ReleasedToOtherParent,
    scope = Dependent,
    years = 2023..,
    cite = "Publication 501, Children of divorced or separated parents (or parents who live apart); \
            Instructions for Form 1040, Who Qualifies as Your Dependent, Children of divorced or separated parents",
)]
#[expect(clippy::too_many_arguments, reason = "one for each condition")]
fn released_to_other_parent(
    under_18: Param<FirstBirthYearUnder18>,
    relationship: In<Relationship>,
    all_year: In<LivedWithYouAllYear>,
    most: In<LivedWithYouMostOfYear>,
    status: In<FilingStatus>,
    born: In<BirthDate>,
    age: In<dependent::RightAge>,
    special: In<Special>,
    signed: In<OnlySignedRelease>,
) -> Eval<bool> {
    let under_18 = under_18.get()?;
    let young = u32::from(born.get()?.year()) >= under_18 && age.get()?;
    Ok(young
        && is_parent(relationship, status)?
        && lived_there(all_year, most)?
        && special.get()?
        && signed.get()?)
}

// Only the first one goes on the form, and only if no dependent makes them a head of household.
#[rule(
    fact = dependent::NamedForStatus,
    scope = Dependent,
    years = 2023..,
    cite = "Instructions for Form 1040, Head of Household, Test 2",
)]
fn named_for_status(
    status: In<FilingStatus>,
    signed: In<dependent::ReleasedToOtherParent>,
    dependent: In<HeadByDependent>,
) -> Eval<bool> {
    Ok(status.get()? == FilingStatus::HeadOfHousehold && signed.get()? && !dependent.get()?)
}

#[rule(
    fact = HeadByDependent,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Head of Household, Tests 1 and 2",
)]
fn head_by_dependent(
    listed: In<ListedDependents>,
    all: List<Dependent, (dependent::ReleasedToOtherParent, dependent::AtHome)>,
    parents: List<Dependent, dependent::ParentWithOwnHome>,
) -> Eval<bool> {
    if !listed.get()? {
        return Ok(false);
    }
    any_known([
        all.only(dependent::ReleasedToOtherParent, |signed| !signed)
            .any(dependent::AtHome, |yes| yes),
        parents.any(dependent::ParentWithOwnHome, |yes| yes),
    ])
}

// Anyone in the family who is young, a student or disabled is a child instead.
#[rule(
    fact = dependent::IsRelative,
    scope = Dependent,
    years = 2023..,
    cite = "Instructions for Form 1040, Who Qualifies as Your Dependent, Steps 1 and 4",
)]
fn is_relative(
    under_19: Param<FirstBirthYearUnder19>,
    relationship: In<Relationship>,
    born: In<BirthDate>,
    age: In<dependent::RightAge>,
) -> Eval<bool> {
    use Relationship::{
        Brother, Daughter, FosterChild, Grandchild, Grandparent, Nephew, Niece, Other, Parent,
        ParentInLaw, Sister, Son, Stepdaughter, Stepson,
    };
    match relationship.get()? {
        Parent | ParentInLaw | Grandparent => Ok(true),
        Other => Ok(false),
        Son | Daughter | Stepson | Stepdaughter | FosterChild | Grandchild | Niece | Nephew
        | Brother | Sister => {
            let under_19 = under_19.get()?;
            Ok(u32::from(born.get()?.year()) < under_19 && !age.get()?)
        }
    }
}

#[rule(
    fact = dependent::SupportedRelative,
    scope = Dependent,
    years = 2023..,
    cite = "Instructions for Form 1040, Who Qualifies as Your Dependent, Steps 4 and 5",
)]
fn supported_relative(
    limit: Param<RelativeIncomeLimit>,
    relative: In<dependent::IsRelative>,
    income: In<GrossIncome>,
    support: In<OverHalfOfSupport>,
    special: In<SpecialRelative>,
) -> Eval<bool> {
    let limit = limit.get()?;
    if !relative.get()? {
        return Ok(false);
    }
    all_known([
        income.get().map(|income| income < limit),
        support.get(),
        special.get().map(|special| !special),
    ])
}

#[rule(
    fact = dependent::Counts,
    scope = Dependent,
    years = 2023..,
    cite = "Instructions for Form 1040, Who Qualifies as Your Dependent",
)]
fn counts(
    relative: In<dependent::IsRelative>,
    child: In<dependent::Supported>,
    released: In<dependent::ClaimedByRelease>,
    signed: In<dependent::ReleasedToOtherParent>,
    supported_relative: In<dependent::SupportedRelative>,
) -> Eval<bool> {
    match relative.get() {
        Ok(true) => supported_relative.get(),
        Ok(false) => any_known([
            all_known([child.get(), signed.get().map(|signed| !signed)]),
            released.get(),
        ]),
        // Until that is known, ask what a child needs, so that a parent sees the questions together.
        Err(unknown) => child.get().and(Err(unknown)),
    }
}

#[rule(
    fact = dependent::AtHome,
    scope = Dependent,
    years = 2023..,
    cite = "Instructions for Form 1040, Who Qualifies as Your Dependent, Step 1; Head of Household, Test 2",
)]
fn at_home(
    relative: In<dependent::IsRelative>,
    all_year: In<LivedWithYouAllYear>,
    most: In<LivedWithYouMostOfYear>,
) -> Eval<bool> {
    if relative.get()? {
        return most.get();
    }
    lived_there(all_year, most)
}

#[rule(
    fact = dependent::ParentWithOwnHome,
    scope = Dependent,
    years = 2023..,
    cite = "Instructions for Form 1040, Head of Household, Test 1",
)]
fn parent_with_own_home(
    relationship: In<Relationship>,
    at_home: In<dependent::AtHome>,
    kept_up: In<KeptUpTheirHome>,
) -> Eval<bool> {
    Ok(relationship.get()? == Relationship::Parent && !at_home.get()? && kept_up.get()?)
}

#[rule(
    fact = KeptUpAHome,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Head of Household, Tests 1 and 2",
)]
fn kept_up_a_home(
    listed: In<ListedDependents>,
    at_home: List<Dependent, dependent::AtHome>,
    paid: In<facts::PaidOverHalfOfHome>,
    parents: List<Dependent, dependent::ParentWithOwnHome>,
) -> Eval<bool> {
    if !listed.get()? {
        return Ok(false);
    }
    any_known([
        parents.any(dependent::ParentWithOwnHome, |yes| yes),
        all_known([at_home.any(dependent::AtHome, |yes| yes), paid.get()]),
    ])
}

// Relatives don't matter for the earned income credit, and neither does a child whom the other parent
// released: that parent can still get it.
#[rule(
    fact = ListedChildren,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 27 (line 27a in 2025), Step 3",
)]
fn listed_children(
    listed: In<ListedDependents>,
    all: List<Dependent, (dependent::IsRelative, dependent::ClaimedByRelease)>,
) -> Eval<bool> {
    if !listed.get()? {
        return Ok(false);
    }
    all.only(dependent::IsRelative, |relative| !relative)
        .any(dependent::ClaimedByRelease, |released| !released)
}

#[rule(
    fact = UnusualDependent,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Who Qualifies as Your Dependent",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "a child who was left off the list matters for two reasons"
)]
fn unusual_dependent(
    limit: Param<EarnedIncomeCreditLimit>,
    joint_limit: Param<EarnedIncomeCreditLimitJoint>,
    any: In<HasDependents>,
    all: List<Dependent, (dependent::ReleasedToOtherParent, dependent::Counts)>,
    listed: In<ListedDependents>,
    children: In<ListedChildren>,
    status: In<FilingStatus>,
    agi: In<Agi>,
    unlisted: In<facts::HasUnlistedChild>,
) -> Eval<bool> {
    let (limit, joint_limit) = read_all!(limit, joint_limit)?;
    if !any.get()? {
        return Ok(false);
    }
    if listed.get() == Ok(false) {
        return unlisted.get();
    }
    // A child who isn't a dependent can still count for the earned income credit, or make someone who
    // only lists relatives a head of household.
    let status = status.get();
    let single = status.clone().map(|status| status == FilingStatus::Single);
    let only_relatives = all_known([single, children.get().map(|any| !any)]);
    let low = join(agi.get(), status)
        .map(|(agi, status)| agi < highest_limit(limit, joint_limit, status));
    let left_out = all_known([any_known([low, only_relatives]), unlisted.get()]);
    let unusual = all
        .only(dependent::ReleasedToOtherParent, |signed| !signed)
        .any(dependent::Counts, |counts| !counts);
    any_known([unusual, left_out])
}

#[rule(
    fact = OverFourDependents,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Dependents, more than four dependents",
)]
fn over_four_dependents(
    any: In<HasDependents>,
    all: List<Dependent, dependent::ReleasedToOtherParent>,
) -> Eval<bool> {
    if !any.get()? {
        return Ok(false);
    }
    let all = all.only(dependent::ReleasedToOtherParent, |signed| !signed);
    Ok(all.count()? > 4)
}

// Someone can say yes at first, and then find that nobody counts.
#[rule(
    fact = ListedDependents,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Who Qualifies as Your Dependent",
)]
fn listed_dependents(any: In<HasDependents>, all: List<Dependent, BirthDate>) -> Eval<bool> {
    if !any.get()? {
        return Ok(false);
    }
    Ok(all.count()? > 0)
}

/// The highest income anyone with this status can have and still get the earned income credit.
fn highest_limit(
    limit: impl Fn(ChildCount) -> Money,
    joint_limit: impl Fn(ChildCount) -> Money,
    status: FilingStatus,
) -> Money {
    if status == FilingStatus::MarriedJoint {
        joint_limit(ChildCount::ThreeChildren)
    } else {
        limit(ChildCount::ThreeChildren)
    }
}

// Only these people are asked what the earned income credit needs to know about a child. The limit is
// the highest one, which is for three children.
#[rule(
    fact = ChildrenWithLowIncome,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 27 (line 27a in 2025), Step 1, question 1",
)]
fn children_with_low_income(
    limit: Param<EarnedIncomeCreditLimit>,
    joint_limit: Param<EarnedIncomeCreditLimitJoint>,
    listed: In<ListedChildren>,
    status: In<FilingStatus>,
    agi: In<Agi>,
) -> Eval<bool> {
    let (limit, joint_limit) = read_all!(limit, joint_limit)?;
    all_known([
        listed.get(),
        join(agi.get(), status.get())
            .map(|(agi, status)| agi < highest_limit(limit, joint_limit, status)),
    ])
}

// Head of household gives them a lower tax, or the same.
#[rule(
    fact = SingleWithChildren,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Filing Status, Head of Household",
)]
fn single_with_children(status: In<FilingStatus>, home: In<KeptUpAHome>) -> Eval<bool> {
    all_known([
        status.get().map(|status| status == FilingStatus::Single),
        home.get(),
    ])
}

#[rule(
    fact = MissesNumberForChildTaxCredit,
    scope = Return,
    years = 2025..,
    cite = "Instructions for Schedule 8812 (Form 1040) (2025), SSN Required Before the Due Date of \
            Your Return To Claim the CTC and ACTC",
)]
fn misses_number(numbers: List<Person, person::SsnValidForWork>) -> Eval<bool> {
    numbers
        .any(person::SsnValidForWork, |valid| valid)
        .map(|any| !any)
}

// Their number only matters once the rest fits.
#[rule(
    fact = dependent::CountsForChildTaxCredit,
    scope = Dependent,
    years = 2023..=2024,
    cite = "Instructions for Form 1040, Who Qualifies as Your Dependent, Step 3, questions 3 and 4",
)]
fn counts_before_2025(
    under_17: Param<FirstBirthYearUnder17>,
    counts: In<dependent::Counts>,
    born: In<BirthDate>,
    number: In<SsnValidForWork>,
) -> Eval<bool> {
    let under_17 = under_17.get()?;
    Ok(u32::from(born.get()?.year()) >= under_17 && counts.get()? && number.get()?)
}

// From 2025 a parent needs such a number too.
#[rule(
    fact = dependent::CountsForChildTaxCredit,
    scope = Dependent,
    years = 2025..,
    cite = "Instructions for Form 1040, Who Qualifies as Your Dependent, Step 3, questions 3 and 4",
)]
fn counts_for_child_tax_credit(
    under_17: Param<FirstBirthYearUnder17>,
    counts: In<dependent::Counts>,
    born: In<BirthDate>,
    number: In<SsnValidForWork>,
    parents: In<MissesNumberForChildTaxCredit>,
) -> Eval<bool> {
    let under_17 = under_17.get()?;
    if u32::from(born.get()?.year()) < under_17 || !counts.get()? {
        return Ok(false);
    }
    all_known([number.get(), parents.get().map(|missing| !missing)])
}

#[rule(
    fact = ChildrenForTaxCredit,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 4",
)]
fn children_for_tax_credit(
    any: In<HasDependents>,
    unusual: In<unhandled::Dependents>,
    late: In<unhandled::LateNumber>,
    all: List<Dependent, dependent::CountsForChildTaxCredit>,
) -> Eval<u32> {
    if !any.get()? {
        return Ok(0);
    }
    let count = all
        .only(dependent::CountsForChildTaxCredit, |yes| yes)
        .count();
    let (_, count) = join(join(unusual.get(), late.get()), count)?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

#[rule(
    fact = OtherDependents,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 6",
)]
fn other_dependents(
    any: In<HasDependents>,
    unusual: In<unhandled::Dependents>,
    late: In<unhandled::LateNumber>,
    all: List<
        Dependent,
        (
            dependent::ReleasedToOtherParent,
            dependent::CountsForChildTaxCredit,
        ),
    >,
) -> Eval<u32> {
    if !any.get()? {
        return Ok(0);
    }
    let count = all
        .only(dependent::ReleasedToOtherParent, |signed| !signed)
        .only(dependent::CountsForChildTaxCredit, |yes| !yes)
        .count();
    let (_, count) = join(join(unusual.get(), late.get()), count)?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

#[rule(
    fact = FullChildTaxCredit,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 5",
)]
fn full_child_tax_credit(
    each: Param<ChildTaxCredit>,
    children: In<ChildrenForTaxCredit>,
) -> Eval<Money> {
    let each = each.get()?;
    Ok(times(each, children.get()?))
}

#[rule(
    fact = FullCreditForOtherDependents,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 7",
)]
fn full_credit_for_other_dependents(
    each: Param<CreditForOtherDependents>,
    others: In<OtherDependents>,
) -> Eval<Money> {
    let each = each.get()?;
    Ok(times(each, others.get()?))
}

#[rule(
    fact = FullChildCredits,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 8",
)]
fn full_child_credits(
    children: In<FullChildTaxCredit>,
    others: In<FullCreditForOtherDependents>,
) -> Eval<Money> {
    let (children, others) = read_all!(children, others)?;
    Ok(children + others)
}

#[rule(
    fact = ChildCreditsAgiLimit,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 9",
)]
fn child_credits_agi_limit(
    start: Param<ChildCreditsPhaseOutStart>,
    status: In<FilingStatus>,
) -> Eval<Money> {
    let start = start.get()?;
    Ok(start(status.get()?))
}

// The amount over the limit is rounded up to the next $1,000.
#[rule(
    fact = AgiOverChildCreditsLimit,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), lines 1 to 3 and 10",
)]
fn agi_over_child_credits_limit(limit: In<ChildCreditsAgiLimit>, agi: In<Agi>) -> Eval<Money> {
    let (limit, agi) = read_all!(limit, agi)?;
    Ok((agi - limit).max(Money::ZERO).round(THOUSAND, Rounding::Up))
}

#[rule(
    fact = ChildCreditsReduction,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 11",
)]
fn child_credits_reduction(
    rate: Param<ChildCreditsPhaseOutRate>,
    full: In<FullChildCredits>,
    over: In<AgiOverChildCreditsLimit>,
) -> Eval<Money> {
    let rate = rate.get()?;
    if full.get()? == Money::ZERO {
        return Ok(Money::ZERO);
    }
    Ok((over.get()? * rate).round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = ChildCreditsAfterIncome,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 12",
)]
fn child_credits_after_income(
    full: In<FullChildCredits>,
    reduction: In<ChildCreditsReduction>,
) -> Eval<Money> {
    let (full, reduction) = read_all!(full, reduction)?;
    Ok((full - reduction).max(Money::ZERO))
}

// Worksheet B is only for credits that stop the return. Publication 590-A says that the credit for saving
// doesn't change the refundable part of these credits, but it does: section 24(d)(1)(B) counts all of them
// together, as this worksheet does.
#[rule(
    fact = TaxForChildCredits,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 13, and Credit Limit Worksheet A",
)]
fn tax_for_child_credits(
    tax: In<TaxBeforeCredits>,
    foreign: In<ForeignTaxCredit>,
    care: In<CareCredit>,
    education: In<EducationCredits>,
    savings: In<SavingsCredit>,
    others: In<NonrefundableCredits>,
) -> Eval<Money> {
    let (tax, foreign, care, education, savings, others) =
        read_all!(tax, foreign, care, education, savings, others)?;
    Ok((tax - foreign - care - education - savings - others).max(Money::ZERO))
}

#[rule(
    fact = ChildCredits,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 14",
)]
fn child_credits(
    available: In<ChildCreditsAfterIncome>,
    refused: In<unhandled::ChildCredits>,
    tax: In<TaxForChildCredits>,
) -> Eval<Money> {
    // Both at once, so that the question comes up with the children and not after their income.
    let (available, _) = read_all!(available, refused)?;
    if available == Money::ZERO {
        return Ok(Money::ZERO);
    }
    Ok(available.min(tax.get()?))
}

#[rule(
    fact = ChildCreditsNotUsed,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 16a",
)]
fn child_credits_not_used(
    available: In<ChildCreditsAfterIncome>,
    used: In<ChildCredits>,
) -> Eval<Money> {
    let (available, used) = read_all!(available, used)?;
    Ok(available - used)
}

#[rule(
    fact = MostRefundableChildTaxCredit,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 16b",
)]
fn most_refundable(
    each: Param<RefundableChildTaxCredit>,
    children: In<ChildrenForTaxCredit>,
) -> Eval<Money> {
    let each = each.get()?;
    Ok(times(each, children.get()?))
}

#[rule(
    fact = RefundableChildTaxCreditLeft,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 17",
)]
fn refundable_child_tax_credit_left(
    not_used: In<ChildCreditsNotUsed>,
    most: In<MostRefundableChildTaxCredit>,
) -> Eval<Money> {
    let (not_used, most) = read_all!(not_used, most)?;
    Ok(not_used.min(most))
}

#[rule(
    fact = WagesForChildTaxCredit,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), lines 18a and 19",
)]
fn wages_for_child_tax_credit(
    floor: Param<RefundableChildTaxCreditIncomeFloor>,
    earned: In<EarnedIncome>,
) -> Eval<Money> {
    let floor = floor.get()?;
    Ok((earned.get()? - floor).max(Money::ZERO))
}

#[rule(
    fact = EnoughWagesForChildTaxCredit,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 19",
)]
fn enough_wages_for_child_tax_credit(wages: In<WagesForChildTaxCredit>) -> Eval<bool> {
    Ok(wages.get()? > Money::ZERO)
}

#[rule(
    fact = HasThreeChildrenForTaxCredit,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 20",
)]
fn has_three_children_for_tax_credit(children: In<ChildrenForTaxCredit>) -> Eval<bool> {
    Ok(children.get()? >= 3)
}

#[rule(
    fact = RefundableChildTaxCreditForWages,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 20",
)]
fn refundable_for_wages(
    rate: Param<RefundableChildTaxCreditRate>,
    wages: In<WagesForChildTaxCredit>,
) -> Eval<Money> {
    let rate = rate.get()?;
    Ok((wages.get()? * rate).round(RoundTo::Dollar, Rounding::HalfUp))
}

// Tax withheld for Social Security only matters with three children or more, when wages alone don't
// give the whole refund.
#[rule(
    fact = PayrollTaxCounts,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 20",
)]
fn payroll_tax_counts(
    left: In<RefundableChildTaxCreditLeft>,
    three: In<HasThreeChildrenForTaxCredit>,
    for_wages: In<RefundableChildTaxCreditForWages>,
) -> Eval<bool> {
    let left = left.get()?;
    if left == Money::ZERO || !three.get()? {
        return Ok(false);
    }
    Ok(for_wages.get()? < left)
}

#[rule(
    fact = PayrollTaxOnWages,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 21, and the Additional Medicare Tax and RRTA Tax Worksheet, lines 1 to 7",
)]
fn payroll_tax_on_wages(
    social_security: List<W2s, w2s::SocialSecurityWithheld>,
    medicare: List<W2s, w2s::MedicareWithheld>,
    half: Param<SelfEmploymentDeductionRate>,
    extra_tax: In<AdditionalMedicareTaxOnWages>,
    extra_withheld: In<AdditionalMedicareWithheld>,
    extra_on_business: In<AdditionalMedicareTaxOnSelfEmployment>,
) -> Eval<Money> {
    let (social_security, medicare) = join(
        social_security.sum(w2s::SocialSecurityWithheld),
        medicare.sum(w2s::MedicareWithheld),
    )?;
    let (half, extra_tax, extra_withheld, extra_on_business) =
        read_all!(half, extra_tax, extra_withheld, extra_on_business)?;
    let extra_half = (extra_on_business * half).round(RoundTo::Dollar, Rounding::HalfUp);
    let paid = (social_security + medicare).round(RoundTo::Dollar, Rounding::HalfUp);
    Ok(paid + extra_tax - extra_withheld + extra_half)
}

#[rule(
    fact = PayrollTax,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), lines 22 and 23",
)]
fn payroll_tax(
    withheld: In<PayrollTaxOnWages>,
    business: In<HalfSelfEmploymentTax>,
) -> Eval<Money> {
    let (withheld, business) = read_all!(withheld, business)?;
    Ok(withheld + business)
}

#[rule(
    fact = CreditsAgainstPayrollTax,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 24",
)]
fn credits_against_payroll_tax(
    earned_income: In<EarnedIncomeCredit>,
    excess: In<ExcessSocialSecurityCredit>,
) -> Eval<Money> {
    let (earned_income, excess) = read_all!(earned_income, excess)?;
    Ok(earned_income + excess)
}

#[rule(
    fact = PayrollTaxOverCredits,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 25",
)]
fn payroll_tax_over_credits(
    paid: In<PayrollTax>,
    credits: In<CreditsAgainstPayrollTax>,
) -> Eval<Money> {
    let (paid, credits) = read_all!(paid, credits)?;
    Ok((paid - credits).max(Money::ZERO))
}

#[rule(
    fact = RefundableChildTaxCreditForIncome,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 26",
)]
fn refundable_child_tax_credit_for_income(
    counts: In<PayrollTaxCounts>,
    for_wages: In<RefundableChildTaxCreditForWages>,
    payroll: In<PayrollTaxOverCredits>,
) -> Eval<Money> {
    let for_wages = for_wages.get()?;
    if !counts.get()? {
        return Ok(for_wages);
    }
    Ok(for_wages.max(payroll.get()?))
}

#[rule(
    fact = RefundedChildTaxCredit,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), line 27",
)]
fn refunded_child_tax_credit(
    left: In<RefundableChildTaxCreditLeft>,
    for_income: In<RefundableChildTaxCreditForIncome>,
) -> Eval<Money> {
    let left = left.get()?;
    if left == Money::ZERO {
        return Ok(Money::ZERO);
    }
    Ok(left.min(for_income.get()?))
}

#[rule(
    fact = ChildCreditsRefused,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Schedule 8812 (Form 1040), Improper Claims",
)]
fn child_credits_refused(
    any: In<HasDependents>,
    available: In<ChildCreditsAfterIncome>,
    refused: In<facts::LostChildCredits>,
) -> Eval<bool> {
    if !any.get()? {
        return Ok(false);
    }
    any_known([
        available.get().map(|credit| credit == Money::ZERO),
        refused.get().map(|yes| !yes),
    ])
    .map(|safe| !safe)
}

pub const RULES: &[Rule] = &[
    STUDENT_UNDER_24,
    COUNTS_AS_DISABLED,
    FULL_CHILD_TAX_CREDIT,
    FULL_CREDIT_FOR_OTHER_DEPENDENTS,
    CHILD_CREDITS_AGI_LIMIT,
    AGI_OVER_CHILD_CREDITS_LIMIT,
    TAX_FOR_CHILD_CREDITS,
    REFUNDABLE_CHILD_TAX_CREDIT_LEFT,
    WAGES_FOR_CHILD_TAX_CREDIT,
    ENOUGH_WAGES_FOR_CHILD_TAX_CREDIT,
    HAS_THREE_CHILDREN_FOR_TAX_CREDIT,
    PAYROLL_TAX_COUNTS,
    PAYROLL_TAX_ON_WAGES,
    PAYROLL_TAX,
    CREDITS_AGAINST_PAYROLL_TAX,
    REFUNDABLE_CHILD_TAX_CREDIT_FOR_INCOME,
    RIGHT_AGE,
    SUPPORTED,
    CLAIMED_BY_RELEASE,
    RELEASED_TO_OTHER_PARENT,
    NAMED_FOR_STATUS,
    HEAD_BY_DEPENDENT,
    IS_RELATIVE,
    SUPPORTED_RELATIVE,
    COUNTS,
    AT_HOME,
    PARENT_WITH_OWN_HOME,
    KEPT_UP_A_HOME,
    LISTED_CHILDREN,
    UNUSUAL_DEPENDENT,
    OVER_FOUR_DEPENDENTS,
    LISTED_DEPENDENTS,
    CHILDREN_WITH_LOW_INCOME,
    SINGLE_WITH_CHILDREN,
    MISSES_NUMBER,
    COUNTS_BEFORE_2025,
    COUNTS_FOR_CHILD_TAX_CREDIT,
    CHILDREN_FOR_TAX_CREDIT,
    OTHER_DEPENDENTS,
    FULL_CHILD_CREDITS,
    CHILD_CREDITS_REDUCTION,
    CHILD_CREDITS_AFTER_INCOME,
    CHILD_CREDITS,
    CHILD_CREDITS_NOT_USED,
    MOST_REFUNDABLE,
    REFUNDABLE_FOR_WAGES,
    PAYROLL_TAX_OVER_CREDITS,
    REFUNDED_CHILD_TAX_CREDIT,
    CHILD_CREDITS_REFUSED,
];

#[cfg(test)]
mod tests;
