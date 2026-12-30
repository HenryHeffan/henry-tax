//! Deductions and taxable income.

use super::numbers::BasicStandardDeduction;
use super::unhandled::{ClaimedBySomeone, Itemizing, Nonresident, OlderOrBlind, OtherStatus};
use super::{Agi, StandardDeduction, TaxableIncome, TemporaryDeductions};
use crate::engine::{Eval, In, Money, Param, Return, Rule, read_all, rule};
use crate::facts::FilingStatus;

#[rule(
    fact = StandardDeduction,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 12 (line 12e in 2025)",
)]
fn standard_deduction(
    amount: Param<BasicStandardDeduction>,
    status: In<FilingStatus>,
    other_status: In<OtherStatus>,
    claimed: In<ClaimedBySomeone>,
    older_or_blind: In<OlderOrBlind>,
    nonresident: In<Nonresident>,
    itemizing: In<Itemizing>,
) -> Eval<Money> {
    let (amount, status, ..) = read_all!(
        amount,
        status,
        other_status,
        claimed,
        older_or_blind,
        nonresident,
        itemizing
    )?;
    Ok(amount(status))
}

#[rule(fact = TaxableIncome, scope = Return, years = 2023..=2024, cite = "Form 1040, line 15")]
fn taxable_income_v2023(agi: In<Agi>, standard: In<StandardDeduction>) -> Eval<Money> {
    let (agi, standard) = read_all!(agi, standard)?;
    Ok((agi - standard).max(Money::ZERO))
}

// 2025 adds the deductions on Schedule 1-A.
#[rule(
    fact = TaxableIncome,
    scope = Return,
    years = 2025..,
    cite = "Form 1040 (2025), lines 13b to 15",
)]
fn taxable_income_v2025(
    agi: In<Agi>,
    standard: In<StandardDeduction>,
    temporary: In<TemporaryDeductions>,
) -> Eval<Money> {
    let (agi, standard, temporary) = read_all!(agi, standard, temporary)?;
    Ok((agi - (standard + temporary)).max(Money::ZERO))
}

pub const RULES: &[Rule] = &[
    STANDARD_DEDUCTION,
    TAXABLE_INCOME_V2023,
    TAXABLE_INCOME_V2025,
];
