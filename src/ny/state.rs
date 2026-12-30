//! New York State income, deductions and tax.

use std::num::NonZeroU32;

use super::numbers::{BasicStandardDeduction, HouseholdCreditSingle, TaxRates, TaxTableLimit};
use super::unhandled::{AddedBack, HighIncome, NotResidentAllYear, OtherState};
use super::{
    Agi, HouseholdCredit, IncomeTax, OtherChanges, StandardDeduction, TaxAfterCredits,
    TaxableIncome, UsBondInterest,
};
use crate::engine::{
    Eval, In, List, Money, Param, Return, RoundTo, Rounding, Rule, Schedule, read_all, rule,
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
fn agi(
    federal: In<us::Agi>,
    us_bonds: In<UsBondInterest>,
    other: In<OtherChanges>,
    resident: In<NotResidentAllYear>,
    added_back: In<AddedBack>,
) -> Eval<Money> {
    let (federal, us_bonds, other, ..) = read_all!(federal, us_bonds, other, resident, added_back)?;
    Ok(federal - us_bonds + other)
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
fn income_tax(
    rates: Param<TaxRates>,
    table_limit: Param<TaxTableLimit>,
    taxable: In<TaxableIncome>,
    status: In<FilingStatus>,
    high_income: In<HighIncome>,
) -> Eval<Money> {
    let (rates, table_limit, taxable, status, _) =
        read_all!(rates, table_limit, taxable, status, high_income)?;
    Ok(tax_on(taxable, rates(status), table_limit))
}

/// Below the limit this is what the printed table shows: the tax on the middle of its row. It
/// comes from the printed schedule, whose amounts are rounded.
fn tax_on(taxable: Money, rates: Schedule, table_limit: Money) -> Money {
    let amount = if taxable < table_limit {
        middle_of_row(taxable)
    } else {
        taxable
    };
    rates.at(amount).round(RoundTo::Dollar, Rounding::HalfUp)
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
    cite = "Instructions for Form IT-201, line 40, table 1",
)]
fn household_credit(
    table: Param<HouseholdCreditSingle>,
    federal_agi: In<us::Agi>,
    other_status: In<OtherStatus>,
    claimed: In<ClaimedBySomeone>,
) -> Eval<Money> {
    let (table, federal_agi, ..) = read_all!(table, federal_agi, other_status, claimed)?;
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
    HOUSEHOLD_CREDIT,
    TAX_AFTER_CREDITS,
];

#[cfg(test)]
mod tests;
