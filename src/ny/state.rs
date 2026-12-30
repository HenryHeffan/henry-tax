//! New York State income, deductions and tax.

use std::num::NonZeroU32;

use super::numbers::{
    BasicStandardDeduction, HouseholdCreditJoint, HouseholdCreditSingle, RecaptureBase,
    RecaptureBenefit, RecaptureFirstLimit, RecaptureFirstRate, RecapturePhaseIn, RecaptureStart,
    RecaptureThreshold, TaxRates, TaxTableLimit, TaxTableRates, TopRate, TopRateThreshold,
};
use super::unhandled::{AddedBack, BondFundDividends, NotResidentAllYear, OtherState};
use super::{
    Agi, GovernmentPensions, HouseholdCredit, IncomeTax, OtherChanges, PensionExclusion,
    RecapturedBenefit, StandardDeduction, TaxAfterCredits, TaxableIncome, UsBondInterest,
};
use crate::engine::{
    Eval, ExactAmount, In, List, Money, Param, Rate, Return, RoundTo, Rounding, Rule, Schedule,
    join, read_all, rule,
};
use crate::facts::{FilingStatus, InterestForms, interest_forms};
use crate::us;
use crate::us::unhandled::{ClaimedBySomeone, Dependents, Itemizing, Nonresident, OtherStatus};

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
    fact = Agi,
    scope = Return,
    years = 2023..,
    cite = "Form IT-201, lines 19 to 33",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each line, and three stop the return"
)]
fn agi(
    federal: In<us::Agi>,
    us_bonds: In<UsBondInterest>,
    government: In<GovernmentPensions>,
    excluded: In<PensionExclusion>,
    other: In<OtherChanges>,
    resident: In<NotResidentAllYear>,
    added_back: In<AddedBack>,
    bond_funds: In<BondFundDividends>,
) -> Eval<Money> {
    let ((federal, other, ..), (us_bonds, government, excluded)) = join(
        read_all!(federal, other, resident, added_back, bond_funds),
        read_all!(us_bonds, government, excluded),
    )?;
    Ok(federal - (us_bonds + government + excluded) + other)
}

#[rule(
    fact = StandardDeduction,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 34",
)]
fn standard_deduction(
    amount: Param<BasicStandardDeduction>,
    status: In<FilingStatus>,
    other_status: In<OtherStatus>,
    claimed: In<ClaimedBySomeone>,
    nonresident: In<Nonresident>,
    itemizing: In<Itemizing>,
) -> Eval<Money> {
    let (amount, status, ..) = read_all!(
        amount,
        status,
        other_status,
        claimed,
        nonresident,
        itemizing
    )?;
    Ok(amount(status))
}

// The exemption on line 36 is only for dependents, and we don't handle those yet.
#[rule(
    fact = TaxableIncome,
    scope = Return,
    years = 2023..,
    cite = "Form IT-201, lines 35 to 38",
)]
fn taxable_income(
    agi: In<Agi>,
    deduction: In<StandardDeduction>,
    dependents: In<Dependents>,
) -> Eval<Money> {
    let (agi, deduction, _) = read_all!(agi, deduction, dependents)?;
    Ok((agi - deduction).max(Money::ZERO))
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

#[rule(
    fact = HouseholdCredit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 40, tables 1 and 2",
)]
fn household_credit(
    single: Param<HouseholdCreditSingle>,
    joint: Param<HouseholdCreditJoint>,
    status: In<FilingStatus>,
    federal_agi: In<us::Agi>,
    other_status: In<OtherStatus>,
    claimed: In<ClaimedBySomeone>,
) -> Eval<Money> {
    let (single, joint, status, federal_agi, ..) =
        read_all!(single, joint, status, federal_agi, other_status, claimed)?;
    let table = if status == FilingStatus::MarriedJoint {
        joint
    } else {
        single
    };
    Ok(table
        .at(federal_agi)
        .round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = TaxAfterCredits,
    scope = Return,
    years = 2023..,
    cite = "Form IT-201, lines 43 to 46",
)]
fn tax_after_credits(
    tax: In<IncomeTax>,
    credit: In<HouseholdCredit>,
    other_state: In<OtherState>,
) -> Eval<Money> {
    let (tax, credit, _) = read_all!(tax, credit, other_state)?;
    Ok((tax - credit).max(Money::ZERO))
}

pub const RULES: &[Rule] = &[
    US_BOND_INTEREST,
    AGI,
    STANDARD_DEDUCTION,
    TAXABLE_INCOME,
    INCOME_TAX,
    RECAPTURED_BENEFIT,
    HOUSEHOLD_CREDIT,
    TAX_AFTER_CREDITS,
];

#[cfg(test)]
mod tests;
