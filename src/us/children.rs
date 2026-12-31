//! The child tax credit, the credit for other dependents and the part that can be refunded, in the
//! order of Schedule 8812.
//!
//! Only someone's own child who lived with them all year is supported. `UnusualDependent` finds the
//! rest, and the return stops.

use std::num::NonZeroU32;

use super::found::{
    ChildCreditsRefused, ChildrenWithLowIncome, SingleWithChildren, UnusualDependent,
};
use super::numbers::{
    ChildCreditsPhaseOutRate, ChildCreditsPhaseOutStart, ChildTaxCredit, CreditForOtherDependents,
    EarnedIncomeCreditLimitWithChildren, FirstBirthYearUnder17, FirstBirthYearUnder19,
    FirstBirthYearUnder24, LastBirthYear, RefundableChildTaxCredit,
    RefundableChildTaxCreditIncomeFloor, RefundableChildTaxCreditRate,
};
use super::{
    AdditionalMedicareTax, AdditionalMedicareWithheld, Agi, ChildCredits, ChildCreditsAfterIncome,
    ChildCreditsNotUsed, ChildCreditsReduction, ChildrenForTaxCredit, EarnedIncomeCredit,
    ExcessSocialSecurityCredit, ForeignTaxCredit, FullChildCredits, MissesNumberForChildTaxCredit,
    MostRefundableChildTaxCredit, NonrefundableCredits, OtherDependents, PayrollTaxOverCredits,
    RefundableChildTaxCreditForWages, RefundedChildTaxCredit, TaxBeforeCredits, Wages, dependent,
    unhandled,
};
use crate::engine::{
    Dependent, Eval, In, List, Money, Param, Person, Return, RoundTo, Rounding, Rule, all_known,
    any_known, join, read_all, rule,
};
use crate::facts::dependent::{
    BirthDate, Disabled, FullTimeStudent, LivedWithYouAllYear, Special, SsnValidForWork,
};
use crate::facts::{self, FilingStatus, HasDependents, Relationship, W2s, person, w2s};

fn times(amount: Money, count: u32) -> Money {
    (0..count)
        .map(|_| amount)
        .fold(Money::ZERO, |sum, one| sum + one)
}

const THOUSAND: RoundTo = RoundTo::Dollars(NonZeroU32::MIN.saturating_add(999));

// The questions about school and disability are only for children who need them.
#[rule(
    fact = dependent::RightAge,
    scope = Dependent,
    years = 2023..,
    cite = "Instructions for Form 1040, Who Qualifies as Your Dependent, Step 1",
)]
fn right_age(
    under_19: Param<FirstBirthYearUnder19>,
    under_24: Param<FirstBirthYearUnder24>,
    last: Param<LastBirthYear>,
    born: In<BirthDate>,
    student: In<FullTimeStudent>,
    disabled: In<Disabled>,
) -> Eval<bool> {
    let (under_19, under_24, last) = read_all!(under_19, under_24, last)?;
    let year = u32::from(born.get()?.year());
    if year > last {
        return Ok(false);
    }
    if year >= under_19 {
        return Ok(true);
    }
    if year >= under_24 && student.get()? {
        return Ok(true);
    }
    disabled.get()
}

#[rule(
    fact = dependent::Supported,
    scope = Dependent,
    years = 2023..,
    cite = "Instructions for Form 1040, Who Qualifies as Your Dependent, Steps 1 and 2",
)]
fn supported(
    relationship: In<Relationship>,
    all_year: In<LivedWithYouAllYear>,
    special: In<Special>,
    age: In<dependent::RightAge>,
) -> Eval<bool> {
    all_known([
        relationship.get().map(|kind| kind != Relationship::Other),
        all_year.get(),
        special.get().map(|special| !special),
        age.get(),
    ])
}

#[rule(
    fact = UnusualDependent,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Who Qualifies as Your Dependent",
)]
fn unusual_dependent(
    any: In<HasDependents>,
    all: List<Dependent, dependent::Supported>,
) -> Eval<bool> {
    if !any.get()? {
        return Ok(false);
    }
    all.any(dependent::Supported, |supported| !supported)
}

// These people could get the earned income credit for a child, which we can't work out. The limit is
// the one for three children, so it can stop some who would get nothing.
#[rule(
    fact = ChildrenWithLowIncome,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 27 (line 27a in 2025), Step 1, question 1",
)]
fn children_with_low_income(
    limit: Param<EarnedIncomeCreditLimitWithChildren>,
    any: In<HasDependents>,
    status: In<FilingStatus>,
    agi: In<Agi>,
) -> Eval<bool> {
    let limit = limit.get()?;
    all_known([
        any.get(),
        join(agi.get(), status.get()).map(|(agi, status)| agi < limit(status)),
    ])
}

// Head of household would usually give them a lower tax.
#[rule(
    fact = SingleWithChildren,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Filing Status, Head of Household",
)]
fn single_with_children(any: In<HasDependents>, status: In<FilingStatus>) -> Eval<bool> {
    all_known([
        any.get(),
        status.get().map(|status| status == FilingStatus::Single),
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

#[rule(
    fact = dependent::CountsForChildTaxCredit,
    scope = Dependent,
    years = 2023..=2024,
    cite = "Instructions for Form 1040, Who Qualifies as Your Dependent, Step 3, questions 3 and 4",
)]
fn counts_before_2025(
    under_17: Param<FirstBirthYearUnder17>,
    born: In<BirthDate>,
    number: In<SsnValidForWork>,
) -> Eval<bool> {
    let under_17 = under_17.get()?;
    Ok(u32::from(born.get()?.year()) >= under_17 && number.get()?)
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
    born: In<BirthDate>,
    number: In<SsnValidForWork>,
    parents: In<MissesNumberForChildTaxCredit>,
) -> Eval<bool> {
    let under_17 = under_17.get()?;
    if u32::from(born.get()?.year()) < under_17 {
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
    all: List<Dependent, dependent::CountsForChildTaxCredit>,
) -> Eval<u32> {
    if !any.get()? {
        return Ok(0);
    }
    unusual.get()?;
    let count = all
        .only(dependent::CountsForChildTaxCredit, |yes| yes)
        .count()?;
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
    all: List<Dependent, dependent::CountsForChildTaxCredit>,
) -> Eval<u32> {
    if !any.get()? {
        return Ok(0);
    }
    unusual.get()?;
    let count = all
        .only(dependent::CountsForChildTaxCredit, |yes| !yes)
        .count()?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

#[rule(
    fact = FullChildCredits,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), lines 5, 7 and 8",
)]
fn full_child_credits(
    each_child: Param<ChildTaxCredit>,
    each_other: Param<CreditForOtherDependents>,
    children: In<ChildrenForTaxCredit>,
    others: In<OtherDependents>,
) -> Eval<Money> {
    let (each_child, each_other) = read_all!(each_child, each_other)?;
    let (children, others) = read_all!(children, others)?;
    Ok(times(each_child, children) + times(each_other, others))
}

// The amount over the limit is rounded up to the next $1,000.
#[rule(
    fact = ChildCreditsReduction,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), lines 1 to 3 and 9 to 11",
)]
fn child_credits_reduction(
    start: Param<ChildCreditsPhaseOutStart>,
    rate: Param<ChildCreditsPhaseOutRate>,
    full: In<FullChildCredits>,
    status: In<FilingStatus>,
    agi: In<Agi>,
) -> Eval<Money> {
    let (start, rate) = read_all!(start, rate)?;
    if full.get()? == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let (status, agi) = read_all!(status, agi)?;
    let over = (agi - start(status)).max(Money::ZERO);
    Ok((over.round(THOUSAND, Rounding::Up) * rate).round(RoundTo::Dollar, Rounding::HalfUp))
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

// Worksheet B is only for credits that stop the return.
#[rule(
    fact = ChildCredits,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), lines 13 and 14, and Credit Limit Worksheet A",
)]
fn child_credits(
    available: In<ChildCreditsAfterIncome>,
    refused: In<unhandled::ChildCredits>,
    tax: In<TaxBeforeCredits>,
    foreign: In<ForeignTaxCredit>,
    others: In<NonrefundableCredits>,
) -> Eval<Money> {
    let available = available.get()?;
    if available == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let (_, tax, foreign, others) = read_all!(refused, tax, foreign, others)?;
    Ok(available.min((tax - foreign - others).max(Money::ZERO)))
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
    fact = RefundableChildTaxCreditForWages,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), lines 18a to 20",
)]
fn refundable_for_wages(
    floor: Param<RefundableChildTaxCreditIncomeFloor>,
    rate: Param<RefundableChildTaxCreditRate>,
    wages: In<Wages>,
) -> Eval<Money> {
    let (floor, rate) = read_all!(floor, rate)?;
    let over = (wages.get()? - floor).max(Money::ZERO);
    Ok((over * rate).round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = PayrollTaxOverCredits,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), lines 21 to 25, and the Additional Medicare Tax and RRTA Tax \
            Worksheet, lines 1 to 6",
)]
fn payroll_tax_over_credits(
    social_security: List<W2s, w2s::SocialSecurityWithheld>,
    medicare: List<W2s, w2s::MedicareWithheld>,
    extra_tax: In<AdditionalMedicareTax>,
    extra_withheld: In<AdditionalMedicareWithheld>,
    earned_income: In<EarnedIncomeCredit>,
    excess: In<ExcessSocialSecurityCredit>,
) -> Eval<Money> {
    let (social_security, medicare) = join(
        social_security.sum(w2s::SocialSecurityWithheld),
        medicare.sum(w2s::MedicareWithheld),
    )?;
    let (extra_tax, extra_withheld) = read_all!(extra_tax, extra_withheld)?;
    let (earned_income, excess) = read_all!(earned_income, excess)?;
    let paid = (social_security + medicare).round(RoundTo::Dollar, Rounding::HalfUp);
    Ok((paid + extra_tax - extra_withheld - earned_income - excess).max(Money::ZERO))
}

// Tax withheld for Social Security only matters with three children or more, when wages alone don't
// give the whole refund. Nobody else is asked for more than they need.
#[rule(
    fact = RefundedChildTaxCredit,
    scope = Return,
    years = 2023..,
    cite = "Schedule 8812 (Form 1040), lines 17, 20, 26 and 27",
)]
fn refunded_child_tax_credit(
    children: In<ChildrenForTaxCredit>,
    not_used: In<ChildCreditsNotUsed>,
    most: In<MostRefundableChildTaxCredit>,
    for_wages: In<RefundableChildTaxCreditForWages>,
    payroll: In<PayrollTaxOverCredits>,
) -> Eval<Money> {
    let children = children.get()?;
    if children == 0 {
        return Ok(Money::ZERO);
    }
    let (not_used, most) = read_all!(not_used, most)?;
    let available = not_used.min(most);
    if available == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let for_wages = for_wages.get()?;
    if children < 3 || for_wages >= available {
        return Ok(available.min(for_wages));
    }
    Ok(available.min(for_wages.max(payroll.get()?)))
}

#[rule(
    fact = ChildCreditsRefused,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Schedule 8812 (Form 1040), Improper Claims",
)]
fn child_credits_refused(
    available: In<ChildCreditsAfterIncome>,
    refused: In<facts::LostChildCredits>,
) -> Eval<bool> {
    any_known([
        available.get().map(|credit| credit == Money::ZERO),
        refused.get().map(|yes| !yes),
    ])
    .map(|safe| !safe)
}

pub const RULES: &[Rule] = &[
    RIGHT_AGE,
    SUPPORTED,
    UNUSUAL_DEPENDENT,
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
