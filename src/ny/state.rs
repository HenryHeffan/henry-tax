//! New York State income, deductions and tax.

use std::num::NonZeroU32;

use super::numbers::{
    BasicStandardDeduction, DependentStandardDeduction, HouseholdCreditEach, HouseholdCreditJoint,
    HouseholdCreditSingle, RecaptureBase, RecaptureBenefit, RecaptureFirstLimit,
    RecaptureFirstRate, RecapturePhaseIn, RecaptureStart, RecaptureThreshold, TaxRates,
    TaxTableLimit, TaxTableRates, TopRate, TopRateThreshold,
};
use super::unhandled::{AddedBack, BondsInHouseholdCredit, NotResidentAllYear, OtherState};
use super::{
    Agi, BondFundDividends, Deduction, DependentExemption, FamilySize, GovernmentPensions,
    HouseholdCredit, IncomeAfterDeduction, IncomeTax, IncomeWithAdditions, OtherChanges,
    PensionExclusion, RecapturedBenefit, ResidentCredit, StandardDeduction, TaxAfterCredits,
    TaxableIncome, TotalCredits, TotalSubtractions, UsBondIncome, UsBondInterest, found, unhandled,
};
use crate::engine::{
    Eval, ExactAmount, In, List, Money, Param, Rate, Return, RoundTo, Rounding, Rule, Schedule,
    join, read_all, rule,
};
use crate::facts::{self, FilingStatus, InterestForms, interest_forms};
use crate::us;
use crate::us::unhandled::{ClaimedBySomeone, Nonresident, OtherStatus, SingleWithChildren};

#[rule(
    fact = UsBondInterest,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 28",
)]
fn us_bond_interest(forms: List<InterestForms, interest_forms::UsBondInterest>) -> Eval<Money> {
    let total = forms.sum(interest_forms::UsBondInterest)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = BondFundDividends,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 28",
)]
fn bond_fund_dividends(
    any: In<found::BondFundDividends>,
    amount: In<facts::new_york::BondFundDividends>,
    over_total: In<unhandled::BondFundDividends>,
) -> Eval<Money> {
    if !any.get()? {
        return Ok(Money::ZERO);
    }
    let (amount, _) = read_all!(amount, over_total)?;
    Ok(amount.round(RoundTo::Dollar, Rounding::HalfUp))
}

// The separate sheet shows each part in whole dollars, but the cents are added before rounding.
#[rule(
    fact = UsBondIncome,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 28",
)]
fn us_bond_income(
    any: In<found::BondFundDividends>,
    interest: List<InterestForms, interest_forms::UsBondInterest>,
    dividends: In<facts::new_york::BondFundDividends>,
    over_total: In<unhandled::BondFundDividends>,
) -> Eval<Money> {
    let interest = interest.sum(interest_forms::UsBondInterest);
    let dividends = any.get().and_then(|any| {
        if any {
            join(dividends.get(), over_total.get()).map(|(dividends, _)| dividends)
        } else {
            Ok(Money::ZERO)
        }
    });
    let (interest, dividends) = join(interest, dividends)?;
    let total = interest + dividends;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = IncomeWithAdditions,
    scope = Return,
    years = 2023..,
    cite = "Form IT-201, lines 19 to 24",
)]
fn income_with_additions(
    federal: In<us::Agi>,
    other: In<OtherChanges>,
    added_back: In<AddedBack>,
) -> Eval<Money> {
    let (federal, other, _) = read_all!(federal, other, added_back)?;
    Ok(federal + other)
}

#[rule(
    fact = TotalSubtractions,
    scope = Return,
    years = 2023..,
    cite = "Form IT-201, lines 25 to 32",
)]
fn total_subtractions(
    us_bonds: In<UsBondIncome>,
    government: In<GovernmentPensions>,
    excluded: In<PensionExclusion>,
    benefits: In<us::TaxableBenefits>,
) -> Eval<Money> {
    let (us_bonds, government, excluded, benefits) =
        read_all!(us_bonds, government, excluded, benefits)?;
    Ok(us_bonds + government + excluded + benefits)
}

#[rule(
    fact = Agi,
    scope = Return,
    years = 2023..,
    cite = "Form IT-201, line 33",
)]
fn agi(
    income: In<IncomeWithAdditions>,
    subtractions: In<TotalSubtractions>,
    resident: In<NotResidentAllYear>,
) -> Eval<Money> {
    let (income, subtractions, _) = read_all!(income, subtractions, resident)?;
    Ok(income - subtractions)
}

#[rule(
    fact = StandardDeduction,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 34",
)]
fn standard_deduction(
    amount: Param<BasicStandardDeduction>,
    if_claimed: Param<DependentStandardDeduction>,
    can_be_claimed: In<us::found::ClaimedBySomeone>,
    status: In<FilingStatus>,
    other_status: In<OtherStatus>,
    claimed: In<ClaimedBySomeone>,
    nonresident: In<Nonresident>,
) -> Eval<Money> {
    let (amount, status, ..) = read_all!(amount, status, other_status, claimed, nonresident)?;
    if can_be_claimed.get()? {
        return if_claimed.get();
    }
    Ok(amount(status))
}

#[rule(
    fact = IncomeAfterDeduction,
    scope = Return,
    years = 2023..,
    cite = "Form IT-201, line 35",
)]
fn income_after_deduction(agi: In<Agi>, deduction: In<Deduction>) -> Eval<Money> {
    let (agi, deduction) = read_all!(agi, deduction)?;
    Ok((agi - deduction).max(Money::ZERO))
}

// Someone who files as single, but should be a head of household, gets the wrong deduction here too.
#[rule(
    fact = TaxableIncome,
    scope = Return,
    years = 2023..,
    cite = "Form IT-201, lines 36 to 38",
)]
fn taxable_income(
    income: In<IncomeAfterDeduction>,
    dependents: In<DependentExemption>,
    single_parent: In<SingleWithChildren>,
) -> Eval<Money> {
    let (income, dependents, _) = read_all!(income, dependents, single_parent)?;
    Ok((income - dependents).max(Money::ZERO))
}

#[rule(
    fact = IncomeTax,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 39",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "the table, the schedule and the worksheets"
)]
fn income_tax(
    rates: Param<TaxRates>,
    table: Param<TaxTableRates>,
    table_limit: Param<TaxTableLimit>,
    taxable: In<TaxableIncome>,
    status: In<FilingStatus>,
    threshold: Param<RecaptureThreshold>,
    agi: In<Agi>,
    recaptured: In<RecapturedBenefit>,
) -> Eval<Money> {
    let (rates, table, table_limit, taxable, status) =
        read_all!(rates, table, table_limit, taxable, status)?;
    let (threshold, agi, recaptured) = read_all!(threshold, agi, recaptured)?;
    let rates = rates(status);
    // The tax computation worksheets use the rate schedule for any amount.
    let tax = if agi > threshold {
        rates.at(taxable).round(RoundTo::Dollar, Rounding::HalfUp)
    } else {
        tax_on(taxable, table(status), rates, table_limit)
    };
    Ok(tax + recaptured)
}

// Worksheets 1 to 16, which differ only in their numbers.
#[rule(
    fact = RecapturedBenefit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, Tax computation, \
            New York adjusted gross income of more than $107,650",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each number in the worksheets"
)]
fn recaptured_benefit(
    rates: Param<TaxRates>,
    threshold: Param<RecaptureThreshold>,
    phase_in: Param<RecapturePhaseIn>,
    first_limit: Param<RecaptureFirstLimit>,
    first_rate: Param<RecaptureFirstRate>,
    start: Param<RecaptureStart>,
    base: Param<RecaptureBase>,
    benefit: Param<RecaptureBenefit>,
    top_threshold: Param<TopRateThreshold>,
    top_rate: Param<TopRate>,
    agi: In<Agi>,
    taxable: In<TaxableIncome>,
    status: In<FilingStatus>,
    other_status: In<OtherStatus>,
) -> Eval<Money> {
    let (agi, threshold) = read_all!(agi, threshold)?;
    if agi <= threshold {
        return Ok(Money::ZERO);
    }
    let (rates, taxable, status, _) = read_all!(rates, taxable, status, other_status)?;
    let (top_threshold, top_rate) = read_all!(top_threshold, top_rate)?;
    let (first_limit, first_rate) = read_all!(first_limit, first_rate)?;
    let (phase_in, start, base, benefit) = read_all!(phase_in, start, base, benefit)?;
    let (first_limit, first_rate) = (first_limit(status), first_rate(status));
    let (start, base, benefit) = (start(status), base(status), benefit(status));

    let dollars = |amount: ExactAmount| amount.round(RoundTo::Dollar, Rounding::HalfUp);
    let from_schedule = dollars(rates(status).at(taxable));
    if agi > top_threshold {
        return Ok(dollars(taxable * top_rate) - from_schedule);
    }
    let benefit = if taxable <= first_limit {
        dollars(taxable * first_rate) - from_schedule
    } else {
        dollars(benefit.at(taxable))
    };
    let excess = (agi - dollars(start.at(taxable))).max(Money::ZERO);
    let share = Rate::ratio(excess.min(phase_in), phase_in, 4, Rounding::HalfUp);
    let share = share.unwrap_or(Rate::ONE);
    Ok(dollars(base.at(taxable)) + dollars(benefit * share))
}

/// Below the limit this is what the printed table shows: the tax on the middle of its row.
fn tax_on(taxable: Money, table: Schedule, rates: Schedule, table_limit: Money) -> Money {
    let tax = if taxable < table_limit {
        table.at(middle_of_row(taxable))
    } else {
        rates.at(taxable)
    };
    tax.round(RoundTo::Dollar, Rounding::HalfUp)
}

/// The middle of a row in the state's table. Rows are $50 wide, but the first is split at $13 and
/// $25.
fn middle_of_row(taxable: Money) -> Money {
    const FIFTY: RoundTo = RoundTo::Dollars(NonZeroU32::MIN.saturating_add(49));
    if taxable < Money::dollars(13) {
        Money::cents(650)
    } else if taxable < Money::dollars(25) {
        Money::dollars(19)
    } else if taxable < Money::dollars(50) {
        Money::cents(3_750)
    } else {
        taxable.round(FIFTY, Rounding::Down) + Money::dollars(25)
    }
}

/// A single filer's dependents add nothing. For everyone else the tables start with two people,
/// because a head of household has at least one dependent.
pub fn for_household(
    status: FilingStatus,
    family: u32,
    federal_agi: Money,
    single: Schedule,
    joint: Schedule,
    each: Schedule,
) -> Money {
    let dollars = |table: Schedule| {
        let exact = table.at(federal_agi);
        exact.round(RoundTo::Dollar, Rounding::HalfUp)
    };
    if status == FilingStatus::Single {
        dollars(single)
    } else {
        dollars(joint) + dollars(each).times(family.saturating_sub(2))
    }
}

#[rule(
    fact = HouseholdCredit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 40, tables 1 and 2",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each part of the printed tables"
)]
fn household_credit(
    single: Param<HouseholdCreditSingle>,
    joint: Param<HouseholdCreditJoint>,
    each: Param<HouseholdCreditEach>,
    status: In<FilingStatus>,
    family: In<FamilySize>,
    federal_agi: In<us::Agi>,
    other_status: In<OtherStatus>,
    can_be_claimed: In<us::found::ClaimedBySomeone>,
    bonds: In<BondsInHouseholdCredit>,
) -> Eval<Money> {
    if can_be_claimed.get()? {
        return Ok(Money::ZERO);
    }
    let (single, joint, each) = read_all!(single, joint, each)?;
    let (status, family, federal_agi, ..) =
        read_all!(status, family, federal_agi, other_status, bonds)?;
    Ok(for_household(
        status,
        family,
        federal_agi,
        single,
        joint,
        each,
    ))
}

#[rule(
    fact = TotalCredits,
    scope = Return,
    years = 2023..,
    cite = "Form IT-201, line 43",
)]
fn total_credits(
    household: In<HouseholdCredit>,
    resident: In<ResidentCredit>,
    other_state: In<OtherState>,
) -> Eval<Money> {
    let (household, resident, _) = read_all!(household, resident, other_state)?;
    Ok(household + resident)
}

#[rule(
    fact = TaxAfterCredits,
    scope = Return,
    years = 2023..,
    cite = "Form IT-201, line 44",
)]
fn tax_after_credits(tax: In<IncomeTax>, credits: In<TotalCredits>) -> Eval<Money> {
    let (tax, credits) = read_all!(tax, credits)?;
    Ok((tax - credits).max(Money::ZERO))
}

pub const RULES: &[Rule] = &[
    US_BOND_INTEREST,
    BOND_FUND_DIVIDENDS,
    US_BOND_INCOME,
    INCOME_WITH_ADDITIONS,
    TOTAL_SUBTRACTIONS,
    AGI,
    STANDARD_DEDUCTION,
    INCOME_AFTER_DEDUCTION,
    TAXABLE_INCOME,
    INCOME_TAX,
    RECAPTURED_BENEFIT,
    HOUSEHOLD_CREDIT,
    TOTAL_CREDITS,
    TAX_AFTER_CREDITS,
];

#[cfg(test)]
mod tests;
