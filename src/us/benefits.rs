//! How much of someone's Social Security is taxed.

use super::numbers::{
    BenefitsFirstLimit, BenefitsFirstRate, BenefitsSecondRate, BenefitsSecondStep,
};
use super::unhandled::{OtherStatus, UnusualBenefits};
use super::{
    Adjustments, Benefits, EarlyWithdrawalPenalty, HalfSelfEmploymentTax, HsaDeduction,
    IncomeForBenefits, IncomeWithoutBenefits, TaxableBenefits, found,
};
use crate::engine::{
    Eval, In, List, Money, Param, Return, RoundTo, Rounding, Rule, read_all, rule,
};
use crate::facts::{self, BenefitForms, FilingStatus, benefit_forms};

#[rule(
    fact = Benefits,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 6a",
)]
fn benefits(forms: List<BenefitForms, benefit_forms::Benefits>) -> Eval<Money> {
    let total = forms.sum(benefit_forms::Benefits)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

// Tax-exempt interest and an IRA deduction would count too, but both stop the return. Student loan
// interest isn't taken off here, because that deduction depends on how much of the benefits is taxed.
#[rule(
    fact = IncomeForBenefits,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, \"Social Security Benefits Worksheet\", lines 2 to 7",
)]
fn income_for_benefits(
    rate: Param<BenefitsFirstRate>,
    benefits: In<Benefits>,
    income: In<IncomeWithoutBenefits>,
    adjustments: In<Adjustments>,
    penalty: In<EarlyWithdrawalPenalty>,
    hsa: In<HsaDeduction>,
    half: In<HalfSelfEmploymentTax>,
) -> Eval<Money> {
    let (rate, benefits, income, adjustments, penalty, hsa, half) =
        read_all!(rate, benefits, income, adjustments, penalty, hsa, half)?;
    let part = (benefits * rate).round(RoundTo::Dollar, Rounding::HalfUp);
    Ok((part + income - adjustments - penalty - hsa - half).max(Money::ZERO))
}

// Nobody is asked unless some of their benefits are taxable, because each of these can only lower
// what is taxed.
// When more was repaid than paid, on every form together, none is taxed, but there can be a deduction.
#[rule(
    fact = found::UnusualBenefits,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, lines 6a and 6b, \"Exception\" and \"Disability payments\"; line 6c",
)]
fn unusual_benefits(
    limit: Param<BenefitsFirstLimit>,
    status: In<FilingStatus>,
    benefits: In<Benefits>,
    income: In<IncomeForBenefits>,
    unusual: In<facts::HasUnusualBenefits>,
) -> Eval<bool> {
    let benefits = benefits.get()?;
    if benefits < Money::ZERO {
        return Ok(true);
    }
    if benefits == Money::ZERO {
        return Ok(false);
    }
    let (limit, status, income) = read_all!(limit, status, income)?;
    if income <= limit(status) {
        return Ok(false);
    }
    unusual.get()
}

#[rule(
    fact = TaxableBenefits,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, \"Social Security Benefits Worksheet\", lines 8 to 18",
)]
#[expect(clippy::too_many_arguments, reason = "one for each number on the form")]
fn taxable_benefits(
    first_limit: Param<BenefitsFirstLimit>,
    second_step: Param<BenefitsSecondStep>,
    first_rate: Param<BenefitsFirstRate>,
    second_rate: Param<BenefitsSecondRate>,
    status: In<FilingStatus>,
    benefits: In<Benefits>,
    income: In<IncomeForBenefits>,
    unusual: In<UnusualBenefits>,
    other_status: In<OtherStatus>,
) -> Eval<Money> {
    let benefits = benefits.get()?;
    if benefits == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let (first_limit, second_step, first_rate, second_rate) =
        read_all!(first_limit, second_step, first_rate, second_rate)?;
    let (status, income, ..) = read_all!(status, income, unusual, other_status)?;
    let part = |amount: Money, rate| (amount * rate).round(RoundTo::Dollar, Rounding::HalfUp);
    let over = (income - first_limit(status)).max(Money::ZERO);
    let step = second_step(status);
    let first = part(over.min(step), first_rate).min(part(benefits, first_rate));
    let second = part((over - step).max(Money::ZERO), second_rate);
    Ok((first + second).min(part(benefits, second_rate)))
}

pub const RULES: &[Rule] = &[
    BENEFITS,
    INCOME_FOR_BENEFITS,
    UNUSUAL_BENEFITS,
    TAXABLE_BENEFITS,
];

#[cfg(test)]
mod tests;
