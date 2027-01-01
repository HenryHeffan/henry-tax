//! The Empire State child credit (Form IT-213).
//!
//! Until 2024 it is a share of what the federal credit was under its rules from 2017, or a fixed
//! amount for each child. From 2025 it has amounts of its own.

use super::child_credit_parts::{
    BeforeIncome, Children, ClaimedFederalCredit, ForFrom4, ForUnder4, From4, Income,
    IncomeOverLimit, IncomeWithinLimit, Least, OldCredit, OldCreditAgainstTax, OldFederalCredit,
    OldRefundedCredit, Reduction, ShareOfOldCredit, Under4,
};
use super::numbers::{
    ChildCreditFederalShare, ChildCreditFirstBirthYear, ChildCreditFirstBirthYearUnder4,
    ChildCreditFrom4, ChildCreditIncomeLimit, ChildCreditLeast, ChildCreditOldAmount,
    ChildCreditOldIncomeFloor, ChildCreditOldReductionRate, ChildCreditOldRefundRate,
    ChildCreditReductionRate, ChildCreditUnder4,
};
use super::unhandled::{BondsInChildCredit, NoncitizenChild, ReleasedChild, UnclearFederalClaim};
use super::{ChildCredit, dependent, found};
use crate::engine::{
    Dependent, Eval, In, List, Money, Param, Rate, Return, RoundTo, Rounding, Rule, join, read_all,
    rule,
};
use crate::facts::dependent::{BirthDate, CitizenOrNational};
use crate::facts::{FilingStatus, HasDependents};
use crate::us;
use std::num::NonZeroU32;

const THOUSAND: RoundTo = RoundTo::Dollars(NonZeroU32::new(1_000).unwrap());

fn dollars(amount: Money) -> Money {
    amount.round(RoundTo::Dollar, Rounding::HalfUp)
}

// A number that isn't valid for work is enough here, so more children can count than for the
// federal child tax credit.
#[rule(
    fact = dependent::CountsForChildCredit,
    scope = Dependent,
    years = 2023..=2024,
    cite = "Instructions for Form IT-213, Qualifying child, and line 4, Note",
)]
fn counts_for_child_credit_v2023(
    first: Param<ChildCreditFirstBirthYear>,
    supported: In<us::dependent::Supported>,
    signed: In<us::dependent::ReleasedToOtherParent>,
    born: In<BirthDate>,
) -> Eval<bool> {
    let first = first.get()?;
    let ((supported, signed), born) = join(join(supported.get(), signed.get()), born.get())?;
    Ok(supported && !signed && u32::from(born.year()) >= first)
}

// The child counts for the parent they lived with for longer, even if the other parent claims them.
//
// New York doesn't say what more than half of the year means for a child who was born or died during it. We use
// the federal meaning, as section 607(a) of the Tax Law does for a term in a comparable context.
#[rule(
    fact = dependent::CountsForChildCredit,
    scope = Dependent,
    years = 2025..,
    cite = "Instructions for Form IT-213 (2025), Qualifying child, and Qualifying child of more than one person",
)]
fn counts_for_child_credit(
    first: Param<ChildCreditFirstBirthYear>,
    supported: In<us::dependent::Supported>,
    born: In<BirthDate>,
) -> Eval<bool> {
    let first = first.get()?;
    let (supported, born) = read_all!(supported, born)?;
    Ok(supported && u32::from(born.year()) >= first)
}

#[rule(
    fact = found::NoncitizenChild,
    scope = Return,
    years = 2025..,
    cite = "Instructions for Form IT-213 (2025), Qualifying child; Tax Law section 606(c-1)(1-a)(D)",
)]
fn noncitizen_child(
    any: In<HasDependents>,
    all: List<Dependent, (dependent::CountsForChildCredit, CitizenOrNational)>,
) -> Eval<bool> {
    if !any.get()? {
        return Ok(false);
    }
    all.only(dependent::CountsForChildCredit, |yes| yes)
        .any(CitizenOrNational, |yes| !yes)
}

// From 2025, the form leaves no doubt that the child has to live with the filer.
#[rule(
    fact = found::ReleasedChild,
    scope = Return,
    years = 2023..=2024,
    cite = "Instructions for Form IT-213, Qualifying child, and line 4",
)]
fn released_child(
    first: Param<ChildCreditFirstBirthYear>,
    any: In<HasDependents>,
    all: List<Dependent, (us::dependent::ClaimedByRelease, BirthDate)>,
) -> Eval<bool> {
    let first = first.get()?;
    if !any.get()? {
        return Ok(false);
    }
    all.only(us::dependent::ClaimedByRelease, |yes| yes)
        .any(BirthDate, |born| u32::from(born.year()) >= first)
}

#[rule(
    fact = Children,
    scope = Return,
    years = 2023..,
    cite = "Form IT-213, line 4 (lines 1 and 3 in 2025)",
)]
fn children(
    any: In<HasDependents>,
    unusual: In<us::unhandled::Dependents>,
    late: In<us::unhandled::LateNumber>,
    all: List<Dependent, dependent::CountsForChildCredit>,
) -> Eval<u32> {
    if !any.get()? {
        return Ok(0);
    }
    let count = all.only(dependent::CountsForChildCredit, |yes| yes).count();
    let (_, count) = join(join(unusual.get(), late.get()), count)?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

#[rule(
    fact = dependent::IsUnder4,
    scope = Dependent,
    years = 2025..,
    cite = "Form IT-213 (2025), line 1",
)]
fn is_under_4(
    first: Param<ChildCreditFirstBirthYearUnder4>,
    counts: In<dependent::CountsForChildCredit>,
    born: In<BirthDate>,
) -> Eval<bool> {
    let first = first.get()?;
    Ok(counts.get()? && u32::from(born.get()?.year()) >= first)
}

#[rule(
    fact = Under4,
    scope = Return,
    years = 2025..,
    cite = "Form IT-213 (2025), line 1",
)]
fn under_4(children: In<Children>, all: List<Dependent, dependent::IsUnder4>) -> Eval<u32> {
    if children.get()? == 0 {
        return Ok(0);
    }
    let count = all.only(dependent::IsUnder4, |yes| yes).count()?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

#[rule(
    fact = From4,
    scope = Return,
    years = 2025..,
    cite = "Form IT-213 (2025), line 3",
)]
fn from_4(children: In<Children>, under_4: In<Under4>) -> Eval<u32> {
    let (children, under_4) = read_all!(children, under_4)?;
    Ok(children.saturating_sub(under_4))
}

#[rule(
    fact = ForUnder4,
    scope = Return,
    years = 2025..,
    cite = "Form IT-213 (2025), line 2",
)]
fn for_under_4(each: Param<ChildCreditUnder4>, children: In<Under4>) -> Eval<Money> {
    let (each, children) = read_all!(each, children)?;
    Ok(each.times(children))
}

#[rule(
    fact = ForFrom4,
    scope = Return,
    years = 2025..,
    cite = "Form IT-213 (2025), line 4",
)]
fn for_from_4(each: Param<ChildCreditFrom4>, children: In<From4>) -> Eval<Money> {
    let (each, children) = read_all!(each, children)?;
    Ok(each.times(children))
}

#[rule(
    fact = BeforeIncome,
    scope = Return,
    years = 2025..,
    cite = "Form IT-213 (2025), line 5",
)]
fn before_income(under_4: In<ForUnder4>, from_4: In<ForFrom4>) -> Eval<Money> {
    let (under_4, from_4) = read_all!(under_4, from_4)?;
    Ok(under_4 + from_4)
}

#[rule(
    fact = Income,
    scope = Return,
    years = 2025..,
    cite = "Instructions for Form IT-213 (2025), line 6",
)]
fn income(agi: In<us::Agi>) -> Eval<Money> {
    Ok(agi.get()?.max(Money::ZERO).round(THOUSAND, Rounding::Down))
}

#[rule(
    fact = IncomeOverLimit,
    scope = Return,
    years = 2025..,
    cite = "Form IT-213 (2025), line 7",
)]
fn income_over_limit(
    limit: Param<ChildCreditIncomeLimit>,
    status: In<FilingStatus>,
    income: In<Income>,
    other_status: In<us::unhandled::OtherStatus>,
) -> Eval<Money> {
    let (limit, status, income, _) = read_all!(limit, status, income, other_status)?;
    Ok((income - limit(status)).max(Money::ZERO))
}

// Until 2024, each $1,000 over the limit counted in full, even if only a part of it was.
#[rule(
    fact = IncomeOverLimit,
    scope = Return,
    years = 2023..=2024,
    cite = "Instructions for Form IT-213, Worksheet A, lines 2 to 6",
)]
fn income_over_limit_v2023(
    limit: Param<ChildCreditIncomeLimit>,
    status: In<FilingStatus>,
    agi: In<us::Agi>,
    other_status: In<us::unhandled::OtherStatus>,
) -> Eval<Money> {
    let (limit, status, agi, _) = read_all!(limit, status, agi, other_status)?;
    let over = (agi - limit(status)).max(Money::ZERO);
    Ok(over.round(THOUSAND, Rounding::Up))
}

#[rule(
    fact = Reduction,
    scope = Return,
    years = 2025..,
    cite = "Form IT-213 (2025), line 8",
)]
fn reduction(rate: Param<ChildCreditReductionRate>, over: In<IncomeOverLimit>) -> Eval<Money> {
    let (rate, over) = read_all!(rate, over)?;
    Ok((over * rate).round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = ChildCredit,
    scope = Return,
    years = 2025..,
    cite = "Form IT-213 (2025), line 9; Form IT-201, line 63",
)]
fn child_credit(
    before: In<BeforeIncome>,
    reduction: In<Reduction>,
    noncitizen: In<NoncitizenChild>,
) -> Eval<Money> {
    let before = before.get();
    if before == Ok(Money::ZERO) {
        return before;
    }
    let credit = join(before, reduction.get())
        .map(|(before, reduction)| (before - reduction).max(Money::ZERO));
    if credit == Ok(Money::ZERO) {
        // Nobody is asked about their children when there is nothing to gain.
        return credit;
    }
    join(credit, noncitizen.get()).map(|(credit, _)| credit)
}

#[rule(
    fact = IncomeWithinLimit,
    scope = Return,
    years = 2023..=2024,
    cite = "Form IT-213, line 3",
)]
fn income_within_limit(
    limit: Param<ChildCreditIncomeLimit>,
    status: In<FilingStatus>,
    agi: In<us::Agi>,
    other_status: In<us::unhandled::OtherStatus>,
) -> Eval<bool> {
    let (limit, status, agi, _) = read_all!(limit, status, agi, other_status)?;
    Ok(agi <= limit(status))
}

// Without one, this return only gets the fixed amount for each child.
#[rule(
    fact = ClaimedFederalCredit,
    scope = Return,
    years = 2023..=2024,
    cite = "Form IT-213, line 2, and Credit calculation",
)]
fn claimed_federal_credit(
    children: In<Children>,
    against_tax: In<us::ChildCredits>,
    refunded: In<us::RefundedChildTaxCredit>,
) -> Eval<bool> {
    if children.get()? == 0 {
        return Ok(false);
    }
    let (against_tax, refunded) = read_all!(against_tax, refunded)?;
    Ok(against_tax + refunded > Money::ZERO)
}

#[rule(
    fact = OldFederalCredit,
    scope = Return,
    years = 2023..=2024,
    cite = "Instructions for Form IT-213, Worksheet A, lines 1, 7 and 8",
)]
fn old_federal_credit(
    each: Param<ChildCreditOldAmount>,
    rate: Param<ChildCreditOldReductionRate>,
    children: In<Children>,
    claimed: In<ClaimedFederalCredit>,
    over: In<IncomeOverLimit>,
) -> Eval<Money> {
    let (each, rate, children, claimed) = read_all!(each, rate, children, claimed)?;
    if !claimed {
        return Ok(Money::ZERO);
    }
    let reduction = (over.get()? * rate).round(RoundTo::Dollar, Rounding::HalfUp);
    Ok((each.times(children) - reduction).max(Money::ZERO))
}

// The worksheet for line 11 is only for credits that stop the federal return.
#[rule(
    fact = OldCreditAgainstTax,
    scope = Return,
    years = 2023..=2024,
    cite = "Instructions for Form IT-213, Worksheet A, lines 9 to 13",
)]
fn old_credit_against_tax(
    credit: In<OldFederalCredit>,
    tax: In<us::TaxForChildCredits>,
) -> Eval<Money> {
    let credit = credit.get()?;
    if credit == Money::ZERO {
        return Ok(Money::ZERO);
    }
    Ok(credit.min(tax.get()?))
}

fn share_of_wages(wages: Money, floor: Money, rate: Rate) -> Money {
    let over = (dollars(wages) - floor).max(Money::ZERO);
    (over * rate).round(RoundTo::Dollar, Rounding::HalfUp)
}

// Someone with children for a federal credit can get none of it, because it isn't refunded and they
// have no tax. Then this is Worksheet B, as if line 2 were a yes.
#[rule(
    fact = found::UnclearFederalClaim,
    scope = Return,
    years = 2023..=2024,
    cite = "Form IT-213, line 2; Tax Law section 606(c-1)(1)",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each part of Worksheet B"
)]
fn unclear_federal_claim(
    each: Param<ChildCreditOldAmount>,
    floor: Param<ChildCreditOldIncomeFloor>,
    rate: Param<ChildCreditOldRefundRate>,
    share: Param<ChildCreditFederalShare>,
    children: In<Children>,
    claimed: In<ClaimedFederalCredit>,
    wages: In<us::EarnedIncome>,
    payroll_tax: In<us::PayrollTaxOverCredits>,
    least: In<Least>,
) -> Eval<bool> {
    let children = children.get()?;
    if children == 0 || claimed.get()? {
        return Ok(false);
    }
    let (each, floor, rate, share, least) = read_all!(each, floor, rate, share, least)?;
    let mut refunded = share_of_wages(wages.get()?, floor, rate);
    if children >= 3 {
        refunded = refunded.max(payroll_tax.get()?);
    }
    let credit = refunded.min(each.times(children)) * share;
    Ok(credit.round(RoundTo::Dollar, Rounding::HalfUp) > least)
}

#[rule(
    fact = OldRefundedCredit,
    scope = Return,
    years = 2023..=2024,
    cite = "Instructions for Form IT-213, Worksheet B",
)]
fn old_refunded_credit(
    floor: Param<ChildCreditOldIncomeFloor>,
    rate: Param<ChildCreditOldRefundRate>,
    credit: In<OldFederalCredit>,
    against_tax: In<OldCreditAgainstTax>,
    wages: In<us::EarnedIncome>,
    children: In<Children>,
    payroll_tax: In<us::PayrollTaxOverCredits>,
) -> Eval<Money> {
    let (floor, rate, credit, against_tax) = read_all!(floor, rate, credit, against_tax)?;
    let left = credit - against_tax;
    if left == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let for_wages = share_of_wages(wages.get()?, floor, rate);
    if for_wages >= left || children.get()? < 3 {
        return Ok(for_wages.min(left));
    }
    Ok(for_wages.max(payroll_tax.get()?).min(left))
}

#[rule(
    fact = OldCredit,
    scope = Return,
    years = 2023..=2024,
    cite = "Form IT-213, line 7 (line 8 in 2023)",
)]
fn old_credit(
    against_tax: In<OldCreditAgainstTax>,
    refunded: In<OldRefundedCredit>,
) -> Eval<Money> {
    let (against_tax, refunded) = read_all!(against_tax, refunded)?;
    Ok(against_tax + refunded)
}

#[rule(
    fact = ShareOfOldCredit,
    scope = Return,
    years = 2023..=2024,
    cite = "Form IT-213, line 8 (line 9 in 2023)",
)]
fn share_of_old_credit(
    share: Param<ChildCreditFederalShare>,
    credit: In<OldCredit>,
) -> Eval<Money> {
    let (share, credit) = read_all!(share, credit)?;
    Ok((credit * share).round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = Least,
    scope = Return,
    years = 2023..=2024,
    cite = "Form IT-213, line 9 (lines 10 to 13 in 2023)",
)]
fn least(
    each: Param<ChildCreditLeast>,
    children: In<Children>,
    within: In<IncomeWithinLimit>,
) -> Eval<Money> {
    let (each, children) = read_all!(each, children)?;
    if children == 0 || !within.get()? {
        return Ok(Money::ZERO);
    }
    Ok(each.times(children))
}

#[rule(
    fact = ChildCredit,
    scope = Return,
    years = 2023..=2024,
    cite = "Form IT-213, line 10 (line 14 in 2023); Form IT-201, line 63",
)]
fn child_credit_v2023(
    share: In<ShareOfOldCredit>,
    least: In<Least>,
    unclear: In<UnclearFederalClaim>,
    released: In<ReleasedChild>,
    bonds: In<BondsInChildCredit>,
) -> Eval<Money> {
    let (share, least, ..) = read_all!(share, least, unclear, released, bonds)?;
    Ok(share.max(least))
}

pub const RULES: &[Rule] = &[
    COUNTS_FOR_CHILD_CREDIT_V2023,
    COUNTS_FOR_CHILD_CREDIT,
    NONCITIZEN_CHILD,
    RELEASED_CHILD,
    UNCLEAR_FEDERAL_CLAIM,
    CHILDREN,
    IS_UNDER_4,
    UNDER_4,
    FROM_4,
    FOR_UNDER_4,
    FOR_FROM_4,
    BEFORE_INCOME,
    INCOME,
    INCOME_OVER_LIMIT,
    INCOME_OVER_LIMIT_V2023,
    REDUCTION,
    CHILD_CREDIT,
    INCOME_WITHIN_LIMIT,
    CLAIMED_FEDERAL_CREDIT,
    OLD_FEDERAL_CREDIT,
    OLD_CREDIT_AGAINST_TAX,
    OLD_REFUNDED_CREDIT,
    OLD_CREDIT,
    SHARE_OF_OLD_CREDIT,
    LEAST,
    CHILD_CREDIT_V2023,
];
