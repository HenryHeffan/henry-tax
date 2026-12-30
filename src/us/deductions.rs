//! Deductions and taxable income.

use super::numbers::{
    BasicStandardDeduction, BornBeforeFor65, ExtraStandardDeduction, SeniorDeductionAmount,
    SeniorDeductionPhaseOutRate, SeniorDeductionPhaseOutStart,
};
use super::unhandled::{ClaimedBySomeone, Itemizing, Nonresident, OtherStatus, SomeoneDied};
use super::{
    Agi, SeniorDeduction, StandardDeduction, TaxableIncome, TemporaryDeductions,
    born_before_january_2, person,
};
use crate::engine::{
    Eval, In, List, Money, Param, Person, Return, RoundTo, Rounding, Rule, join, read_all, rule,
};
use crate::facts::FilingStatus;
use crate::facts::person::{BirthDate, Blind, SsnValidForWork};

// Someone who died may not have reached 65. The standard deduction stops the return for that.
#[rule(
    fact = person::Is65,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 1040, line 12, Standard Deduction Chart",
)]
fn is_65(year: Param<BornBeforeFor65>, born: In<BirthDate>) -> Eval<bool> {
    let (year, born) = read_all!(year, born)?;
    Ok(born_before_january_2(born, year))
}

#[rule(
    fact = StandardDeduction,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 12 (line 12e in 2025)",
)]
#[expect(clippy::too_many_arguments, reason = "most only stop the return")]
fn standard_deduction(
    amount: Param<BasicStandardDeduction>,
    extra: Param<ExtraStandardDeduction>,
    status: In<FilingStatus>,
    older: List<Person, person::Is65>,
    blind: List<Person, Blind>,
    other_status: In<OtherStatus>,
    claimed: In<ClaimedBySomeone>,
    died: In<SomeoneDied>,
    nonresident: In<Nonresident>,
    itemizing: In<Itemizing>,
) -> Eval<Money> {
    let older = older.only(person::Is65, |yes| yes).count();
    let blind = blind.only(Blind, |yes| yes).count();
    let boxes = join(older, blind).map(|(older, blind)| older + blind);
    let gaps = join(
        join(other_status.get(), join(claimed.get(), died.get())),
        join(nonresident.get(), itemizing.get()),
    );
    let ((boxes, _), (amount, extra, status)) =
        join(join(boxes, gaps), read_all!(amount, extra, status))?;
    let extra: Money = std::iter::repeat_n(extra(status), boxes).sum();
    Ok(amount(status) + extra)
}

// The income here is AGI, because the return stops for income earned abroad.
#[rule(
    fact = SeniorDeduction,
    scope = Return,
    years = 2025..,
    cite = "Schedule 1-A (Form 1040), Part V",
)]
fn senior_deduction(
    amount: Param<SeniorDeductionAmount>,
    start: Param<SeniorDeductionPhaseOutStart>,
    rate: Param<SeniorDeductionPhaseOutRate>,
    status: In<FilingStatus>,
    agi: In<Agi>,
    people: List<Person, person::GetsSeniorDeduction>,
) -> Eval<Money> {
    let people = people
        .only(person::GetsSeniorDeduction, |yes| yes)
        .count()?;
    if people == 0 {
        return Ok(Money::ZERO);
    }
    let (amount, start, rate, status, agi) = read_all!(amount, start, rate, status, agi)?;
    let over = (agi - start(status)).max(Money::ZERO);
    let less = (over * rate).round(RoundTo::Dollar, Rounding::HalfUp);
    let each = (amount - less).max(Money::ZERO);
    Ok(std::iter::repeat_n(each, people).sum())
}

#[rule(
    fact = person::GetsSeniorDeduction,
    scope = Person,
    years = 2025..,
    cite = "Schedule 1-A (Form 1040), lines 36a and 36b",
)]
fn gets_senior_deduction(older: In<person::Is65>, ssn: In<SsnValidForWork>) -> Eval<bool> {
    // Asks about the number only once someone is known to be 65.
    if !older.get()? {
        return Ok(false);
    }
    ssn.get()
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
    senior: In<SeniorDeduction>,
    temporary: In<TemporaryDeductions>,
) -> Eval<Money> {
    let (agi, standard, senior, temporary) = read_all!(agi, standard, senior, temporary)?;
    Ok((agi - (standard + senior + temporary)).max(Money::ZERO))
}

pub const RULES: &[Rule] = &[
    IS_65,
    STANDARD_DEDUCTION,
    GETS_SENIOR_DEDUCTION,
    SENIOR_DEDUCTION,
    TAXABLE_INCOME_V2023,
    TAXABLE_INCOME_V2025,
];
