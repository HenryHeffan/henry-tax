//! The earned income credit for people without a qualifying child. Someone with a dependent and an
//! income low enough for the credit stops, so nobody here has one.
//!
//! The amounts come first. The other questions are only for people whose amounts allow a credit.

use std::num::NonZeroU32;

use super::found::{
    ChildrenWithLowIncome, EarnedIncomeCreditIncome, ListedChildren, LowEarnedIncome, TooFewMonths,
};
use super::numbers::{
    BornBeforeFor25, BornBeforeFor65, ChildCount, EarnedIncomeCreditFullIncome,
    EarnedIncomeCreditInvestmentLimit, EarnedIncomeCreditLimit, EarnedIncomeCreditLimitJoint,
    EarnedIncomeCreditMost, EarnedIncomeCreditPhaseOutRate, EarnedIncomeCreditPhaseOutStart,
    EarnedIncomeCreditPhaseOutStartJoint, EarnedIncomeCreditRate, LastBirthYear,
};
use super::{
    Agi, BarredFromEarnedIncomeCredit, CapitalGain, EarnedIncome, EarnedIncomeCredit,
    EarnedIncomeCreditChildren, EarnedIncomeCreditFallsFrom, EarnedIncomeCreditForWages,
    EarnedIncomeCreditIncomeLimit, ForgoesEarnedIncomeCredit, InvestmentIncomeForCredit,
    OrdinaryDividends, PossibleEarnedIncomeCredit, TaxableInterest, born_before_january_2,
    dependent, found, unhandled,
};
use crate::engine::{
    Dependent, Eval, ExactAmount, In, List, Money, Param, Person, Rate, Return, RoundTo, Rounding,
    Rule, all_known, any_known, join, read_all, rule,
};
use crate::facts::person::{BirthDate, SsnValidForWork};
use crate::facts::{
    ClaimerFiles, FilingStatus, IsAnothersQualifyingChild, contact, dependent as child,
};

// The credit has no test of whether the child supports themselves, but `Supported` does. It doesn't
// lose anyone the credit, because a child who fails it stops the return, listed or not.
#[rule(
    fact = dependent::CountsForEarnedIncomeCredit,
    scope = Dependent,
    years = 2023..,
    cite = "Instructions for Form 1040, line 27 (line 27a in 2025), Step 3 and \
            Social security number (SSN)",
)]
fn counts_for_earned_income_credit(
    supported: In<dependent::Supported>,
    number: In<child::SsnValidForWork>,
) -> Eval<bool> {
    all_known([supported.get(), number.get()])
}

// The months raise a question that nobody else has to answer, so this only looks at someone who counts.
#[rule(
    fact = dependent::TooFewMonths,
    scope = Dependent,
    years = 2023..,
    cite = "Publication 501, Residency Test; Schedule EIC (Form 1040), line 6",
)]
fn too_few_months(
    last: Param<LastBirthYear>,
    supported: In<dependent::Supported>,
    all_year: In<child::LivedWithYouAllYear>,
    born: In<child::BirthDate>,
    months: In<child::MonthsLivedWithYou>,
) -> Eval<bool> {
    let last = last.get()?;
    if !supported.get()? || all_year.get()? || u32::from(born.get()?.year()) == last {
        return Ok(false);
    }
    Ok(months.get()? < 6)
}

#[rule(
    fact = TooFewMonths,
    scope = Return,
    years = 2023..,
    cite = "Publication 501, Residency Test; Schedule EIC (Form 1040), line 6",
)]
fn too_few_months_found(
    low: In<ChildrenWithLowIncome>,
    all: List<Dependent, dependent::TooFewMonths>,
) -> Eval<bool> {
    if !low.get()? {
        return Ok(false);
    }
    all.any(dependent::TooFewMonths, |few| few)
}

#[rule(
    fact = EarnedIncomeCreditChildren,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 27 (line 27a in 2025), Step 1, question 1",
)]
fn earned_income_credit_children(
    low: In<ChildrenWithLowIncome>,
    unusual: In<unhandled::Dependents>,
    months: In<unhandled::MonthsAtHome>,
    all: List<Dependent, dependent::CountsForEarnedIncomeCredit>,
) -> Eval<u32> {
    if !low.get()? {
        return Ok(0);
    }
    let count = all
        .only(dependent::CountsForEarnedIncomeCredit, |yes| yes)
        .count();
    let (_, count) = join(join(unusual.get(), months.get()), count)?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

#[rule(
    fact = EarnedIncomeCreditIncomeLimit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 27 (line 27a in 2025), Step 1, question 1, \
            and Step 5, question 3",
)]
fn earned_income_credit_income_limit(
    limit: Param<EarnedIncomeCreditLimit>,
    joint_limit: Param<EarnedIncomeCreditLimitJoint>,
    status: In<FilingStatus>,
    children: In<EarnedIncomeCreditChildren>,
) -> Eval<Money> {
    let (limit, joint_limit) = read_all!(limit, joint_limit)?;
    let (status, children) = read_all!(status, children)?;
    let limit = if status == FilingStatus::MarriedJoint {
        joint_limit
    } else {
        limit
    };
    Ok(limit(ChildCount::new(children)))
}

#[rule(
    fact = EarnedIncomeCreditFallsFrom,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Worksheet A for the earned income credit, line 5",
)]
fn earned_income_credit_falls_from(
    start: Param<EarnedIncomeCreditPhaseOutStart>,
    joint_start: Param<EarnedIncomeCreditPhaseOutStartJoint>,
    status: In<FilingStatus>,
    children: In<EarnedIncomeCreditChildren>,
) -> Eval<Money> {
    let (start, joint_start) = read_all!(start, joint_start)?;
    let (status, children) = read_all!(status, children)?;
    let start = if status == FilingStatus::MarriedJoint {
        joint_start
    } else {
        start
    };
    Ok(start(ChildCount::new(children)))
}

// One person of the right age is enough. Someone born on January 1 counts as 65 for the standard
// deduction but not here. There is no age test for someone with a child, even if the child has no
// valid number and only the credit without children is left: Step 3 skips Step 4 for them.
#[rule(
    fact = LowEarnedIncome,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 27 (line 27a in 2025), Step 1, question 1; Step 3, \
            questions 1 and 2; and Step 4, question 2",
)]
fn low_earned_income(
    year: Param<BornBeforeFor25>,
    older: Param<BornBeforeFor65>,
    limit: In<EarnedIncomeCreditIncomeLimit>,
    agi: In<Agi>,
    children: In<ListedChildren>,
    births: List<Person, BirthDate>,
) -> Eval<bool> {
    let (year, older) = read_all!(year, older)?;
    all_known([
        join(agi.get(), limit.get()).map(|(agi, limit)| agi < limit),
        any_known([
            children.get(),
            births.any(BirthDate, |born| {
                born_before_january_2(born, year) && u32::from(born.year()) >= older
            }),
        ]),
    ])
}

// Tax-exempt interest counts too, but it stops the return. A loss counts as zero.
#[rule(
    fact = InvestmentIncomeForCredit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 27 (line 27a in 2025), Step 2, question 1",
)]
fn investment_income_for_credit(
    interest: In<TaxableInterest>,
    dividends: In<OrdinaryDividends>,
    gains: In<CapitalGain>,
) -> Eval<Money> {
    let (interest, dividends, gains) = read_all!(interest, dividends, gains)?;
    Ok(interest + dividends + gains.max(Money::ZERO))
}

#[rule(
    fact = EarnedIncomeCreditIncome,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 27 (line 27a in 2025), Step 2, question 2, \
            and Step 5, question 3",
)]
fn earned_income_credit_income(
    most_investments: Param<EarnedIncomeCreditInvestmentLimit>,
    low: In<LowEarnedIncome>,
    limit: In<EarnedIncomeCreditIncomeLimit>,
    investments: In<InvestmentIncomeForCredit>,
    wages: In<EarnedIncome>,
) -> Eval<bool> {
    let most_investments = most_investments.get()?;
    all_known([
        low.get(),
        investments.get().map(|income| income <= most_investments),
        join(wages.get(), limit.get()).map(|(wages, limit)| wages < limit),
    ])
}

/// What the printed table is made from.
#[derive(Clone, Copy)]
struct Table {
    rate: Rate,
    full_income: Money,
    most: Money,
    phase_out_start: Money,
    phase_out_rate: Rate,
    limit: Money,
}

impl Table {
    /// The credit for an income, from the middle of its row in the printed table. Rows are $50
    /// wide, and the last one ends at the limit. A row that reaches the income where the credit
    /// stops rising, or starts falling, has the whole credit.
    fn credit(self, income: Money) -> Money {
        const FIFTY: RoundTo = RoundTo::Dollars(NonZeroU32::MIN.saturating_add(49));
        const HALF: Rate = Rate::billionths(500_000_000);
        if income >= self.limit {
            return Money::ZERO;
        }
        let from = income.round(FIFTY, Rounding::Down);
        let to = (from + Money::dollars(50)).min(self.limit);
        let middle = ((from + to) * HALF).round(RoundTo::Cent, Rounding::HalfUp);
        let exact = if to <= self.full_income {
            middle * self.rate
        } else if from < self.phase_out_start {
            ExactAmount::from(self.most)
        } else {
            ExactAmount::from(self.most) - (middle - self.phase_out_start) * self.phase_out_rate
        };
        exact
            .round(RoundTo::Dollar, Rounding::HalfUp)
            .max(Money::ZERO)
    }
}

#[rule(
    fact = EarnedIncomeCreditForWages,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Worksheets A and B for the earned income credit, lines 2 and 7, \
            and the EIC Table",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "the table is made from six numbers"
)]
fn earned_income_credit_for_wages(
    rate: Param<EarnedIncomeCreditRate>,
    full_income: Param<EarnedIncomeCreditFullIncome>,
    most: Param<EarnedIncomeCreditMost>,
    fall_rate: Param<EarnedIncomeCreditPhaseOutRate>,
    allowed: In<EarnedIncomeCreditIncome>,
    children: In<EarnedIncomeCreditChildren>,
    start: In<EarnedIncomeCreditFallsFrom>,
    limit: In<EarnedIncomeCreditIncomeLimit>,
    wages: In<EarnedIncome>,
) -> Eval<Money> {
    if !allowed.get()? {
        return Ok(Money::ZERO);
    }
    let (children, wages) = read_all!(children, wages)?;
    // The printed table starts at $1.
    if wages <= Money::ZERO {
        return Ok(Money::ZERO);
    }
    let children = ChildCount::new(children);
    let table = Table {
        rate: rate.get()?(children),
        full_income: full_income.get()?(children),
        most: most.get()?(children),
        phase_out_start: start.get()?,
        phase_out_rate: fall_rate.get()?(children),
        limit: limit.get()?,
    };
    Ok(table.credit(wages))
}

// The worksheet only looks up AGI when it isn't the same as the wages, and is high enough for the
// credit to be falling. Below that, looking it up could give less.
#[rule(
    fact = PossibleEarnedIncomeCredit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Worksheet A for the earned income credit, lines 3 to 6",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "the table is made from six numbers"
)]
fn possible_earned_income_credit(
    rate: Param<EarnedIncomeCreditRate>,
    full_income: Param<EarnedIncomeCreditFullIncome>,
    most: Param<EarnedIncomeCreditMost>,
    fall_rate: Param<EarnedIncomeCreditPhaseOutRate>,
    for_wages: In<EarnedIncomeCreditForWages>,
    children: In<EarnedIncomeCreditChildren>,
    start: In<EarnedIncomeCreditFallsFrom>,
    limit: In<EarnedIncomeCreditIncomeLimit>,
    agi: In<Agi>,
) -> Eval<Money> {
    let for_wages = for_wages.get()?;
    if for_wages == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let (children, agi) = read_all!(children, agi)?;
    let children = ChildCount::new(children);
    let table = Table {
        rate: rate.get()?(children),
        full_income: full_income.get()?(children),
        most: most.get()?(children),
        phase_out_start: start.get()?,
        phase_out_rate: fall_rate.get()?(children),
        limit: limit.get()?,
    };
    if agi < table.phase_out_start {
        return Ok(for_wages);
    }
    Ok(for_wages.min(table.credit(agi)))
}

// The filer's own home only matters without a child: Step 3 skips Step 4, even if the child has no valid
// number. For a child, what counts is where they lived with the filer. Nobody who files jointly can be
// someone else's qualifying child here.
#[rule(
    fact = BarredFromEarnedIncomeCredit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 27 (line 27a in 2025), Step 1, question 2, \
            Step 3, questions 1, 2 and 6, and Step 4, questions 3 to 5",
)]
fn barred_from_earned_income_credit(
    possible: In<PossibleEarnedIncomeCredit>,
    status: In<FilingStatus>,
    children: In<ListedChildren>,
    numbers: List<Person, SsnValidForWork>,
    home: In<contact::MainHomeInUs>,
    child: In<IsAnothersQualifyingChild>,
) -> Eval<bool> {
    if possible.get()? == Money::ZERO {
        return Ok(false);
    }
    let child = if status.get()? == FilingStatus::MarriedJoint {
        Ok(false)
    } else {
        child.get()
    };
    any_known([
        numbers.any(SsnValidForWork, |valid| !valid),
        all_known([children.get().map(|any| !any), home.get().map(|home| !home)]),
        child,
    ])
}

#[rule(
    fact = EarnedIncomeCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, line 27 (line 27a in 2025); Instructions for Form 1040, line 27 (line 27a in 2025), \
            Step 4, question 6",
)]
fn earned_income_credit(
    possible: In<PossibleEarnedIncomeCredit>,
    barred: In<BarredFromEarnedIncomeCredit>,
    can_be_claimed: In<found::ClaimedBySomeone>,
    claimer_files: In<ClaimerFiles>,
    refused_before: In<unhandled::EarnedIncomeCredit>,
) -> Eval<Money> {
    let possible = possible.get()?;
    if possible == Money::ZERO || barred.get()? {
        return Ok(Money::ZERO);
    }
    // Unlike the other tests, the instructions don't say to check line 27c for this one.
    if can_be_claimed.get()? && claimer_files.get()? {
        return Ok(Money::ZERO);
    }
    refused_before.get()?;
    Ok(possible)
}

// The instructions say to check the box at some of the tests, but not at the ones for income and age.
// Someone without wages gets to line 2 of the worksheet, which is zero, or stops at a test that also
// says to check it.
//
// Read literally, Step 1, question 2 also has people without a valid Social Security number check it
// when their age or investment income rules them out later. We leave it blank for them, because it
// changes no tax, and everyone with a low income would have to be asked about their number.
#[rule(
    fact = ForgoesEarnedIncomeCredit,
    scope = Return,
    years = 2025..,
    cite = "Instructions for Form 1040 (2025), line 27a, Steps 1 and 4; Worksheet A, line 2",
)]
fn forgoes_earned_income_credit(
    allowed: In<EarnedIncomeCreditIncome>,
    for_wages: In<EarnedIncomeCreditForWages>,
    barred: In<BarredFromEarnedIncomeCredit>,
) -> Eval<bool> {
    if !allowed.get()? {
        return Ok(false);
    }
    Ok(for_wages.get()? == Money::ZERO || barred.get()?)
}

pub const RULES: &[Rule] = &[
    COUNTS_FOR_EARNED_INCOME_CREDIT,
    TOO_FEW_MONTHS,
    TOO_FEW_MONTHS_FOUND,
    EARNED_INCOME_CREDIT_CHILDREN,
    EARNED_INCOME_CREDIT_INCOME_LIMIT,
    EARNED_INCOME_CREDIT_FALLS_FROM,
    LOW_EARNED_INCOME,
    INVESTMENT_INCOME_FOR_CREDIT,
    EARNED_INCOME_CREDIT_INCOME,
    EARNED_INCOME_CREDIT_FOR_WAGES,
    POSSIBLE_EARNED_INCOME_CREDIT,
    BARRED_FROM_EARNED_INCOME_CREDIT,
    EARNED_INCOME_CREDIT,
    FORGOES_EARNED_INCOME_CREDIT,
];

#[cfg(test)]
mod tests;
