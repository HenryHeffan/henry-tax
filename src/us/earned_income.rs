//! The earned income credit for people without a qualifying child. Someone with a dependent and an
//! income low enough for the credit stops, so nobody here has one.
//!
//! The amounts come first. The other questions are only for people whose amounts allow a credit.

use std::num::NonZeroU32;

use super::children::has_listed;
use super::found::{EarnedIncomeCreditIncome, LowEarnedIncome};
use super::numbers::{
    BornBeforeFor25, BornBeforeFor65, EarnedIncomeCreditFullIncome,
    EarnedIncomeCreditInvestmentLimit, EarnedIncomeCreditLimit, EarnedIncomeCreditMost,
    EarnedIncomeCreditPhaseOutStart, EarnedIncomeCreditRate,
};
use super::{
    Agi, BarredFromEarnedIncomeCredit, CapitalGainDistributions, EarnedIncomeCredit,
    EarnedIncomeCreditForWages, ForgoesEarnedIncomeCredit, InvestmentIncomeForCredit,
    OrdinaryDividends, PossibleEarnedIncomeCredit, TaxableInterest, Wages, born_before_january_2,
    unhandled,
};
use crate::engine::{
    Dependent, Eval, ExactAmount, In, List, Money, Param, Person, Rate, Return, RoundTo, Rounding,
    Rule, all_known, any_known, join, read_all, rule,
};
use crate::facts::person::{BirthDate, SsnValidForWork};
use crate::facts::{FilingStatus, HasDependents, IsAnothersQualifyingChild, contact, dependent};

// With a dependent, `ChildrenWithLowIncome` stops the return instead.
//
// One person of the right age is enough. Someone born on January 1 counts as 65 for the standard
// deduction but not here.
#[rule(
    fact = LowEarnedIncome,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 27 (line 27a in 2025)",
)]
fn low_earned_income(
    limit: Param<EarnedIncomeCreditLimit>,
    year: Param<BornBeforeFor25>,
    older: Param<BornBeforeFor65>,
    status: In<FilingStatus>,
    agi: In<Agi>,
    any: In<HasDependents>,
    dependents: List<Dependent, dependent::BirthDate>,
    births: List<Person, BirthDate>,
) -> Eval<bool> {
    let (limit, year, older) = read_all!(limit, year, older)?;
    let limit = status.get().map(limit);
    all_known([
        join(agi.get(), limit).map(|(agi, limit)| agi < limit),
        has_listed(any, dependents).map(|any| !any),
        births.any(BirthDate, |born| {
            born_before_january_2(born, year) && u32::from(born.year()) >= older
        }),
    ])
}

// Tax-exempt interest counts too, but it stops the return.
#[rule(
    fact = InvestmentIncomeForCredit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 27 (line 27a in 2025), Step 2, question 1",
)]
fn investment_income_for_credit(
    interest: In<TaxableInterest>,
    dividends: In<OrdinaryDividends>,
    gains: In<CapitalGainDistributions>,
) -> Eval<Money> {
    let (interest, dividends, gains) = read_all!(interest, dividends, gains)?;
    Ok(interest + dividends + gains)
}

#[rule(
    fact = EarnedIncomeCreditIncome,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 27 (line 27a in 2025), Step 2, question 2, \
            and Step 5, question 3",
)]
fn earned_income_credit_income(
    limit: Param<EarnedIncomeCreditLimit>,
    most_investments: Param<EarnedIncomeCreditInvestmentLimit>,
    low: In<LowEarnedIncome>,
    status: In<FilingStatus>,
    investments: In<InvestmentIncomeForCredit>,
    wages: In<Wages>,
) -> Eval<bool> {
    let (limit, most_investments) = read_all!(limit, most_investments)?;
    let limit = status.get().map(limit);
    all_known([
        low.get(),
        investments.get().map(|income| income <= most_investments),
        join(wages.get(), limit).map(|(wages, limit)| wages < limit),
    ])
}

/// What the printed table is made from.
#[derive(Clone, Copy)]
struct Table {
    rate: Rate,
    full_income: Money,
    most: Money,
    phase_out_start: Money,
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
            ExactAmount::from(self.most) - (middle - self.phase_out_start) * self.rate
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
    cite = "Instructions for Form 1040, Worksheet A for the earned income credit, line 2, \
            and the EIC Table",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "the table is made from five numbers"
)]
fn earned_income_credit_for_wages(
    rate: Param<EarnedIncomeCreditRate>,
    full_income: Param<EarnedIncomeCreditFullIncome>,
    most: Param<EarnedIncomeCreditMost>,
    start: Param<EarnedIncomeCreditPhaseOutStart>,
    limit: Param<EarnedIncomeCreditLimit>,
    allowed: In<EarnedIncomeCreditIncome>,
    status: In<FilingStatus>,
    wages: In<Wages>,
) -> Eval<Money> {
    if !allowed.get()? {
        return Ok(Money::ZERO);
    }
    let (status, wages) = read_all!(status, wages)?;
    // The printed table starts at $1.
    if wages <= Money::ZERO {
        return Ok(Money::ZERO);
    }
    let table = Table {
        rate: rate.get()?,
        full_income: full_income.get()?,
        most: most.get()?,
        phase_out_start: start.get()?(status),
        limit: limit.get()?(status),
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
    reason = "the table is made from five numbers"
)]
fn possible_earned_income_credit(
    rate: Param<EarnedIncomeCreditRate>,
    full_income: Param<EarnedIncomeCreditFullIncome>,
    most: Param<EarnedIncomeCreditMost>,
    start: Param<EarnedIncomeCreditPhaseOutStart>,
    limit: Param<EarnedIncomeCreditLimit>,
    for_wages: In<EarnedIncomeCreditForWages>,
    status: In<FilingStatus>,
    agi: In<Agi>,
) -> Eval<Money> {
    let for_wages = for_wages.get()?;
    if for_wages == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let (status, agi) = read_all!(status, agi)?;
    let table = Table {
        rate: rate.get()?,
        full_income: full_income.get()?,
        most: most.get()?,
        phase_out_start: start.get()?(status),
        limit: limit.get()?(status),
    };
    if agi < table.phase_out_start {
        return Ok(for_wages);
    }
    Ok(for_wages.min(table.credit(agi)))
}

// Only a single filer can be someone else's qualifying child here.
#[rule(
    fact = BarredFromEarnedIncomeCredit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 27 (line 27a in 2025), Step 1, question 2, \
            and Step 4, questions 3 to 5",
)]
fn barred_from_earned_income_credit(
    possible: In<PossibleEarnedIncomeCredit>,
    status: In<FilingStatus>,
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
        home.get().map(|home| !home),
        child,
    ])
}

#[rule(
    fact = EarnedIncomeCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, line 27 (line 27a in 2025)",
)]
fn earned_income_credit(
    possible: In<PossibleEarnedIncomeCredit>,
    barred: In<BarredFromEarnedIncomeCredit>,
    refused_before: In<unhandled::EarnedIncomeCredit>,
) -> Eval<Money> {
    let possible = possible.get()?;
    if possible == Money::ZERO || barred.get()? {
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
