//! Taxes that start at higher incomes: Forms 6251, 8959 and 8960.

use super::numbers::{
    AdditionalMedicareTaxRate, AdditionalMedicareTaxThreshold, MedicareTaxRate,
    MedicareWithholdingThreshold, MinimumTaxExemption, MinimumTaxHigherRate,
    MinimumTaxHigherRateStart, MinimumTaxHigherRateSubtraction, MinimumTaxPhaseOutRate,
    MinimumTaxPhaseOutStart, MinimumTaxRate, NetInvestmentIncomeTaxRate,
    NetInvestmentIncomeTaxThreshold,
};
use super::unhandled::{IncentiveStock, OtherStatus, SelfEmploymentTax, UnexplainedW2Amount};
use super::{
    AdditionalMedicareTax, AdditionalMedicareWithheld, Agi, AlternativeMinimumTax, IncomeTax,
    NetInvestmentIncome, NetInvestmentIncomeTax, OtherIncome, TaxableInterest, TemporaryDeductions,
    person,
};
use crate::engine::{
    Eval, ExactAmount, In, List, Money, Param, Person, Rate, Return, RoundTo, Rounding, Rule, join,
    read_all, rule,
};
use crate::facts::{FilingStatus, W2s, w2s};

fn dollars(amount: ExactAmount) -> Money {
    amount.round(RoundTo::Dollar, Rounding::HalfUp)
}

// Tips an employer didn't hear about, self-employment and railroad pay all stop the return.
#[rule(
    fact = AdditionalMedicareTax,
    scope = Return,
    years = 2023..,
    cite = "Form 8959, Parts I and IV",
)]
fn additional_medicare_tax(
    threshold: Param<AdditionalMedicareTaxThreshold>,
    rate: Param<AdditionalMedicareTaxRate>,
    status: In<FilingStatus>,
    wages: List<W2s, w2s::MedicareWages>,
    other_status: In<OtherStatus>,
    self_employment: In<SelfEmploymentTax>,
    unexplained: In<UnexplainedW2Amount>,
) -> Eval<Money> {
    let wages = wages.sum(w2s::MedicareWages);
    let ((threshold, rate, status, ..), wages) = join(
        read_all!(
            threshold,
            rate,
            status,
            other_status,
            self_employment,
            unexplained
        ),
        wages,
    )?;
    let wages = wages.round(RoundTo::Dollar, Rounding::HalfUp);
    let over = (wages - threshold(status)).max(Money::ZERO);
    Ok(dollars(over * rate))
}

#[rule(
    fact = person::MedicareWages,
    scope = Person,
    years = 2023..,
    cite = "Form 8959, line 1",
)]
fn medicare_wages(wages: List<W2s, w2s::MedicareWages>) -> Eval<Money> {
    wages.sum(w2s::MedicareWages)
}

// An employer withholds the extra tax once it has paid one person over $200,000, which can be on
// more than one W-2. Otherwise the form is only filed when the total is over the limit. Without
// it, a few cents too many in box 6 don't count.
#[rule(
    fact = AdditionalMedicareWithheld,
    scope = Return,
    years = 2023..,
    cite = "Form 8959, Part V; Instructions for Form 8959, Who Must File",
)]
fn additional_medicare_withheld(
    threshold: Param<AdditionalMedicareTaxThreshold>,
    one_job: Param<MedicareWithholdingThreshold>,
    rate: Param<MedicareTaxRate>,
    status: In<FilingStatus>,
    wages: List<W2s, w2s::MedicareWages>,
    people: List<Person, person::MedicareWages>,
    withheld: List<W2s, w2s::MedicareWithheld>,
) -> Eval<Money> {
    let (threshold, one_job, rate, status) = read_all!(threshold, one_job, rate, status)?;
    let wages = wages.sum(w2s::MedicareWages)?;
    let most = people.largest(person::MedicareWages)?;
    if wages <= threshold(status) && most.is_none_or(|most| most <= one_job) {
        return Ok(Money::ZERO);
    }
    let round = |amount: Money| amount.round(RoundTo::Dollar, Rounding::HalfUp);
    let withheld = round(withheld.sum(w2s::MedicareWithheld)?);
    Ok((withheld - dollars(round(wages) * rate)).max(Money::ZERO))
}

#[rule(
    fact = NetInvestmentIncome,
    scope = Return,
    years = 2023..,
    cite = "Form 8960, Parts I and II, and line 12",
)]
fn net_investment_income(interest: In<TaxableInterest>, other: In<OtherIncome>) -> Eval<Money> {
    let (interest, _) = read_all!(interest, other)?;
    Ok(interest.max(Money::ZERO))
}

// The income here is AGI, because the return stops for income earned abroad.
#[rule(
    fact = NetInvestmentIncomeTax,
    scope = Return,
    years = 2023..,
    cite = "Form 8960, lines 13 to 17",
)]
fn net_investment_income_tax(
    threshold: Param<NetInvestmentIncomeTaxThreshold>,
    rate: Param<NetInvestmentIncomeTaxRate>,
    status: In<FilingStatus>,
    agi: In<Agi>,
    net: In<NetInvestmentIncome>,
    other_status: In<OtherStatus>,
) -> Eval<Money> {
    let (threshold, rate, status, agi, net, _) =
        read_all!(threshold, rate, status, agi, net, other_status)?;
    let over = (agi - threshold(status)).max(Money::ZERO);
    Ok(dollars(net.min(over) * rate))
}

// Line 1 takes the standard deduction off and line 2a adds it back. The deduction for people who
// are 65 or older doesn't count here either, so what is left is AGI less the other deductions on
// Schedule 1-A.
#[rule(
    fact = AlternativeMinimumTax,
    scope = Return,
    years = 2023..=2024,
    cite = "Form 6251, Parts I and II",
)]
#[expect(clippy::too_many_arguments, reason = "one for each number on the form")]
fn alternative_minimum_tax_v2023(
    exemption: Param<MinimumTaxExemption>,
    phase_out: Param<MinimumTaxPhaseOutStart>,
    phase_out_rate: Param<MinimumTaxPhaseOutRate>,
    higher_start: Param<MinimumTaxHigherRateStart>,
    rate: Param<MinimumTaxRate>,
    higher_rate: Param<MinimumTaxHigherRate>,
    subtraction: Param<MinimumTaxHigherRateSubtraction>,
    status: In<FilingStatus>,
    agi: In<Agi>,
    income_tax: In<IncomeTax>,
    stock: In<IncentiveStock>,
) -> Eval<Money> {
    let (agi, income_tax, status, _) = read_all!(agi, income_tax, status, stock)?;
    let (exemption, phase_out, phase_out_rate) = read_all!(exemption, phase_out, phase_out_rate)?;
    let (higher_start, rate, higher_rate, subtraction) =
        read_all!(higher_start, rate, higher_rate, subtraction)?;
    let numbers = MinimumTax {
        exemption: exemption(status),
        phase_out: phase_out(status),
        phase_out_rate,
        higher_start: higher_start(status),
        rate,
        higher_rate,
        subtraction: subtraction(status),
    };
    Ok(numbers.more_than(agi, income_tax))
}

#[rule(
    fact = AlternativeMinimumTax,
    scope = Return,
    years = 2025..,
    cite = "Form 6251, Parts I and II",
)]
#[expect(clippy::too_many_arguments, reason = "one for each number on the form")]
fn alternative_minimum_tax_v2025(
    exemption: Param<MinimumTaxExemption>,
    phase_out: Param<MinimumTaxPhaseOutStart>,
    phase_out_rate: Param<MinimumTaxPhaseOutRate>,
    higher_start: Param<MinimumTaxHigherRateStart>,
    rate: Param<MinimumTaxRate>,
    higher_rate: Param<MinimumTaxHigherRate>,
    subtraction: Param<MinimumTaxHigherRateSubtraction>,
    status: In<FilingStatus>,
    agi: In<Agi>,
    temporary: In<TemporaryDeductions>,
    income_tax: In<IncomeTax>,
    stock: In<IncentiveStock>,
) -> Eval<Money> {
    let (agi, temporary, income_tax, status, _) =
        read_all!(agi, temporary, income_tax, status, stock)?;
    let (exemption, phase_out, phase_out_rate) = read_all!(exemption, phase_out, phase_out_rate)?;
    let (higher_start, rate, higher_rate, subtraction) =
        read_all!(higher_start, rate, higher_rate, subtraction)?;
    let numbers = MinimumTax {
        exemption: exemption(status),
        phase_out: phase_out(status),
        phase_out_rate,
        higher_start: higher_start(status),
        rate,
        higher_rate,
        subtraction: subtraction(status),
    };
    Ok(numbers.more_than(agi - temporary, income_tax))
}

/// One filing status's numbers in Part II of Form 6251.
struct MinimumTax {
    exemption: Money,
    phase_out: Money,
    phase_out_rate: Rate,
    higher_start: Money,
    rate: Rate,
    higher_rate: Rate,
    subtraction: Money,
}

impl MinimumTax {
    /// Lines 5 to 11: how much more it is than the income tax.
    fn more_than(self, income: Money, income_tax: Money) -> Money {
        let shrink = dollars((income - self.phase_out).max(Money::ZERO) * self.phase_out_rate);
        let exemption = (self.exemption - shrink).max(Money::ZERO);
        let left = (income - exemption).max(Money::ZERO);
        let tentative = if left <= self.higher_start {
            dollars(left * self.rate)
        } else {
            dollars(left * self.higher_rate) - self.subtraction
        };
        (tentative - income_tax).max(Money::ZERO)
    }
}

pub const RULES: &[Rule] = &[
    MEDICARE_WAGES,
    ADDITIONAL_MEDICARE_TAX,
    ADDITIONAL_MEDICARE_WITHHELD,
    NET_INVESTMENT_INCOME,
    NET_INVESTMENT_INCOME_TAX,
    ALTERNATIVE_MINIMUM_TAX_V2023,
    ALTERNATIVE_MINIMUM_TAX_V2025,
];

#[cfg(test)]
mod tests;
