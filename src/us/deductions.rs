//! Deductions and taxable income.

use super::numbers::{
    BasicStandardDeduction, BornBeforeFor65, BusinessDeductionRate, DependentDeductionLeast,
    DependentDeductionMore, ExtraStandardDeduction, SeniorDeductionAmount,
    SeniorDeductionPhaseOutRate, SeniorDeductionPhaseOutStart,
};
use super::unhandled::BusinessOverLimit;
use super::unhandled::{
    BrieflyHeldDividends, ClaimedBySomeone, Nonresident, OtherStatus, PartnershipLoss, SomeoneDied,
    SpecialDividends,
};
use super::{
    AdditionalDeductions, Agi, BusinessDeduction, BusinessDeductionLimit, Deduction,
    IncomeBeforeBusinessDeduction, IncomeWithoutLowerRates, LowerRateIncome, ReitDeduction,
    ReitDividends, SeniorDeduction, SeniorDeductionEach, SeniorDeductionExcess,
    SeniorDeductionLimit, SeniorDeductionReduction, StandardDeduction, TaxableIncome,
    TemporaryDeductions, TotalDeductions, born_before_january_2, person,
};
use super::{BusinessDeductionBeforeLimit, EarnedIncome, found};
use super::{QualifiedBusinessDeduction, QualifiedBusinessIncome};
use crate::engine::{
    Eval, In, List, Money, Param, Person, Return, RoundTo, Rounding, Rule, join, read_all, rule,
};
use crate::facts::person::{BirthDate, Blind, SsnValidForWork};
use crate::facts::{DividendForms, FilingStatus, dividend_forms};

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
    cite = "Instructions for Form 1040, line 12 (line 12e in 2025), and Standard Deduction Worksheet for Dependents",
)]
#[expect(clippy::too_many_arguments, reason = "most only stop the return")]
fn standard_deduction(
    amount: Param<BasicStandardDeduction>,
    extra: Param<ExtraStandardDeduction>,
    least: Param<DependentDeductionLeast>,
    more: Param<DependentDeductionMore>,
    earned: In<EarnedIncome>,
    can_be_claimed: In<found::ClaimedBySomeone>,
    status: In<FilingStatus>,
    older: List<Person, person::Is65>,
    blind: List<Person, Blind>,
    other_status: In<OtherStatus>,
    claimed: In<ClaimedBySomeone>,
    died: In<SomeoneDied>,
    nonresident: In<Nonresident>,
) -> Eval<Money> {
    let older = older.only(person::Is65, |yes| yes).count();
    let blind = blind.only(Blind, |yes| yes).count();
    let boxes = join(older, blind).map(|(older, blind)| older + blind);
    let gaps = join(
        join(other_status.get(), join(claimed.get(), died.get())),
        nonresident.get(),
    );
    let ((boxes, _), (amount, extra, status)) =
        join(join(boxes, gaps), read_all!(amount, extra, status))?;
    let extra: Money = std::iter::repeat_n(extra(status), boxes).sum();
    let mut basic = amount(status);
    if can_be_claimed.get()? {
        let (least, more, earned) = read_all!(least, more, earned)?;
        basic = basic.min(least.max(earned + more));
    }
    Ok(basic + extra)
}

// The income here is AGI, because the return stops for income earned abroad.
#[rule(
    fact = SeniorDeductionLimit,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 32",
)]
fn senior_deduction_limit(
    limit: Param<SeniorDeductionPhaseOutStart>,
    status: In<FilingStatus>,
) -> Eval<Money> {
    let (limit, status) = read_all!(limit, status)?;
    Ok(limit(status))
}

#[rule(
    fact = SeniorDeductionExcess,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), lines 31 to 33",
)]
fn senior_deduction_excess(agi: In<Agi>, limit: In<SeniorDeductionLimit>) -> Eval<Money> {
    let (agi, limit) = read_all!(agi, limit)?;
    Ok((agi - limit).max(Money::ZERO))
}

#[rule(
    fact = SeniorDeductionReduction,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 34",
)]
fn senior_deduction_reduction(
    rate: Param<SeniorDeductionPhaseOutRate>,
    excess: In<SeniorDeductionExcess>,
) -> Eval<Money> {
    let (rate, excess) = read_all!(rate, excess)?;
    Ok((excess * rate).round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = SeniorDeductionEach,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 35",
)]
fn senior_deduction_each(
    amount: Param<SeniorDeductionAmount>,
    less: In<SeniorDeductionReduction>,
) -> Eval<Money> {
    let (amount, less) = read_all!(amount, less)?;
    Ok((amount - less).max(Money::ZERO))
}

#[rule(
    fact = person::SeniorDeduction,
    scope = Person,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), lines 36a and 36b",
)]
fn senior_deduction_for_one(
    gets: In<person::GetsSeniorDeduction>,
    each: In<SeniorDeductionEach>,
) -> Eval<Money> {
    if !gets.get()? {
        return Ok(Money::ZERO);
    }
    each.get()
}

#[rule(
    fact = SeniorDeduction,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 37",
)]
fn senior_deduction(people: List<Person, person::SeniorDeduction>) -> Eval<Money> {
    people.sum(person::SeniorDeduction)
}

#[rule(
    fact = AdditionalDeductions,
    scope = Return,
    years = 2025..,
    cite = "Form 1040 (2025), line 13b; Schedule 1-A (Form 1040), line 38",
)]
fn additional_deductions(
    senior: In<SeniorDeduction>,
    temporary: In<TemporaryDeductions>,
) -> Eval<Money> {
    let (senior, temporary) = read_all!(senior, temporary)?;
    Ok(senior + temporary)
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

#[rule(
    fact = IncomeBeforeBusinessDeduction,
    scope = Return,
    years = 2023..=2024,
    cite = "Instructions for Form 8995, line 11",
)]
fn income_before_business_deduction_v2023(agi: In<Agi>, deduction: In<Deduction>) -> Eval<Money> {
    let (agi, deduction) = read_all!(agi, deduction)?;
    Ok((agi - deduction).max(Money::ZERO))
}

// 2025 adds the deductions on Schedule 1-A.
#[rule(
    fact = IncomeBeforeBusinessDeduction,
    scope = Return,
    years = 2025..,
    cite = "Instructions for Form 8995 (2025), line 11",
)]
fn income_before_business_deduction_v2025(
    agi: In<Agi>,
    deduction: In<Deduction>,
    additional: In<AdditionalDeductions>,
) -> Eval<Money> {
    let (agi, deduction, additional) = read_all!(agi, deduction, additional)?;
    Ok((agi - (deduction + additional)).max(Money::ZERO))
}

#[rule(
    fact = ReitDividends,
    scope = Return,
    years = 2023..,
    cite = "Form 8995, line 6; Form 8995-A, line 28",
)]
fn reit_dividends(forms: List<DividendForms, dividend_forms::Section199a>) -> Eval<Money> {
    let total = forms.sum(dividend_forms::Section199a)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

// Box 5 can include dividends on shares held for 45 days or less, which stop the return.
#[rule(
    fact = ReitDeduction,
    scope = Return,
    years = 2023..,
    cite = "Form 8995, lines 6 to 10; Form 8995-A, lines 28 to 32",
)]
fn reit_deduction(
    rate: Param<BusinessDeductionRate>,
    reit: In<ReitDividends>,
    special: In<SpecialDividends>,
    loss: In<PartnershipLoss>,
    briefly_held: In<BrieflyHeldDividends>,
) -> Eval<Money> {
    let reit = reit.get()?;
    if reit == Money::ZERO {
        // Nobody else is asked about an old loss.
        return Ok(Money::ZERO);
    }
    let (rate, ..) = read_all!(rate, special, loss, briefly_held)?;
    Ok((reit * rate).round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = QualifiedBusinessDeduction,
    scope = Return,
    years = 2023..,
    cite = "Form 8995, lines 4 and 5",
)]
fn qualified_business_deduction(
    rate: Param<BusinessDeductionRate>,
    business: In<QualifiedBusinessIncome>,
) -> Eval<Money> {
    let (rate, business) = read_all!(rate, business)?;
    Ok((business.max(Money::ZERO) * rate).round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = BusinessDeductionBeforeLimit,
    scope = Return,
    years = 2023..,
    cite = "Form 8995, line 10",
)]
fn business_deduction_before_limit(
    reit: In<ReitDeduction>,
    business: In<QualifiedBusinessDeduction>,
) -> Eval<Money> {
    let (reit, business) = read_all!(reit, business)?;
    Ok(reit + business)
}

#[rule(
    fact = IncomeWithoutLowerRates,
    scope = Return,
    years = 2023..,
    cite = "Form 8995, lines 11 to 13; Form 8995-A, lines 33 to 35",
)]
fn income_without_lower_rates(
    income: In<IncomeBeforeBusinessDeduction>,
    lower_rate: In<LowerRateIncome>,
) -> Eval<Money> {
    let (income, lower_rate) = read_all!(income, lower_rate)?;
    Ok((income - lower_rate).max(Money::ZERO))
}

#[rule(
    fact = BusinessDeductionLimit,
    scope = Return,
    years = 2023..,
    cite = "Form 8995, line 14; Form 8995-A, line 36",
)]
fn business_deduction_limit(
    rate: Param<BusinessDeductionRate>,
    income: In<IncomeWithoutLowerRates>,
) -> Eval<Money> {
    let (rate, income) = read_all!(rate, income)?;
    Ok((income * rate).round(RoundTo::Dollar, Rounding::HalfUp))
}

// Above an income limit this goes on Form 8995-A, whose Part IV works REIT dividends out the same
// way. The limits on wages and property there are only about a business.
#[rule(
    fact = BusinessDeduction,
    scope = Return,
    years = 2023..,
    cite = "Form 8995, line 15; Form 8995-A, lines 37 to 39",
)]
fn business_deduction(
    before: In<BusinessDeductionBeforeLimit>,
    limit: In<BusinessDeductionLimit>,
    over_limit: In<BusinessOverLimit>,
) -> Eval<Money> {
    let before = before.get()?;
    if before == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let (limit, _) = read_all!(limit, over_limit)?;
    Ok(before.min(limit))
}

#[rule(
    fact = TotalDeductions,
    scope = Return,
    years = 2023..=2024,
    cite = "Form 1040, line 14",
)]
fn total_deductions_v2023(
    deduction: In<Deduction>,
    business: In<BusinessDeduction>,
) -> Eval<Money> {
    let (deduction, business) = read_all!(deduction, business)?;
    Ok(deduction + business)
}

#[rule(
    fact = TotalDeductions,
    scope = Return,
    years = 2025..,
    cite = "Form 1040 (2025), line 14",
)]
fn total_deductions_v2025(
    deduction: In<Deduction>,
    business: In<BusinessDeduction>,
    additional: In<AdditionalDeductions>,
) -> Eval<Money> {
    let (deduction, business, additional) = read_all!(deduction, business, additional)?;
    Ok(deduction + business + additional)
}

#[rule(
    fact = TaxableIncome,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, line 15",
)]
fn taxable_income(agi: In<Agi>, deductions: In<TotalDeductions>) -> Eval<Money> {
    let (agi, deductions) = read_all!(agi, deductions)?;
    Ok((agi - deductions).max(Money::ZERO))
}

pub const RULES: &[Rule] = &[
    IS_65,
    STANDARD_DEDUCTION,
    GETS_SENIOR_DEDUCTION,
    SENIOR_DEDUCTION_LIMIT,
    SENIOR_DEDUCTION_EXCESS,
    SENIOR_DEDUCTION_REDUCTION,
    SENIOR_DEDUCTION_EACH,
    SENIOR_DEDUCTION_FOR_ONE,
    SENIOR_DEDUCTION,
    ADDITIONAL_DEDUCTIONS,
    INCOME_BEFORE_BUSINESS_DEDUCTION_V2023,
    INCOME_BEFORE_BUSINESS_DEDUCTION_V2025,
    REIT_DIVIDENDS,
    REIT_DEDUCTION,
    QUALIFIED_BUSINESS_DEDUCTION,
    BUSINESS_DEDUCTION_BEFORE_LIMIT,
    INCOME_WITHOUT_LOWER_RATES,
    BUSINESS_DEDUCTION_LIMIT,
    BUSINESS_DEDUCTION,
    TOTAL_DEDUCTIONS_V2023,
    TOTAL_DEDUCTIONS_V2025,
    TAXABLE_INCOME,
];
