//! Taxes that start at higher incomes: Forms 6251, 8959 and 8960.

use super::numbers::{
    AdditionalMedicareTaxRate, AdditionalMedicareTaxThreshold, LowerRateMiddleLimit,
    LowerRateMiddleRate, LowerRateTopRate, LowerRateZeroLimit, MedicareTaxRate,
    MedicareWithholdingThreshold, MinimumTaxExemption, MinimumTaxHigherRate,
    MinimumTaxHigherRateStart, MinimumTaxHigherRateSubtraction, MinimumTaxPhaseOutRate,
    MinimumTaxPhaseOutStart, MinimumTaxRate, NetInvestmentIncomeTaxRate,
    NetInvestmentIncomeTaxThreshold,
};
use super::unhandled::{IncentiveStock, OtherStatus, SelfEmploymentTax, UnexplainedW2Amount};
use super::{
    AdditionalMedicareTax, AdditionalMedicareWithheld, Agi, AlternativeMinimumTax,
    BusinessDeduction, CapitalGainDistributions, IncomeTax, InvestmentTaxDeduction,
    ItemizedDeductions, Itemizes, LowerRateIncome, MinimumTaxIncome, NetInvestmentIncome,
    NetInvestmentIncomeTax, OrdinaryDividends, OtherIncome, PropertyTaxPaid, StateIncomeTaxPaid,
    StateTaxDeduction, TaxableIncome, TaxableInterest, TemporaryDeductions, person,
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

// Payments from IRAs and plans at work aren't investment income. An annuity someone bought is, but
// its code D stops the return.
// Any reasonable method may be used to find the part of the state tax that is for investment income.
// We use its share of AGI, and the income tax's share of the state and local taxes if those are
// limited.
#[rule(
    fact = InvestmentTaxDeduction,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8960, line 9b, and Reasonable method allocations",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "three kinds of income and three of tax"
)]
fn investment_tax_deduction(
    interest: In<TaxableInterest>,
    dividends: In<OrdinaryDividends>,
    gains: In<CapitalGainDistributions>,
    agi: In<Agi>,
    itemizes: In<Itemizes>,
    deducted: In<StateTaxDeduction>,
    income_tax: In<StateIncomeTaxPaid>,
    property_tax: In<PropertyTaxPaid>,
) -> Eval<Money> {
    let (income, taxes) = join(
        read_all!(interest, dividends, gains, agi),
        read_all!(itemizes, deducted, income_tax, property_tax),
    )?;
    let ((interest, dividends, gains, agi), (itemizes, deducted, income_tax, property_tax)) =
        (income, taxes);
    let share = |part: Money, whole| Rate::ratio(part, whole, 4, Rounding::HalfUp);
    let investment = share((interest + dividends + gains).min(agi), agi);
    let income_tax_share = share(income_tax, income_tax + property_tax);
    Ok(match (itemizes, investment, income_tax_share) {
        (true, Some(investment), Some(income_tax_share)) => {
            dollars(dollars(deducted * income_tax_share) * investment)
        }
        _ => Money::ZERO,
    })
}

#[rule(
    fact = NetInvestmentIncome,
    scope = Return,
    years = 2023..,
    cite = "Form 8960, Parts I and II, and line 12",
)]
fn net_investment_income(
    interest: In<TaxableInterest>,
    dividends: In<OrdinaryDividends>,
    gains: In<CapitalGainDistributions>,
    state_tax: In<InvestmentTaxDeduction>,
    other: In<OtherIncome>,
) -> Eval<Money> {
    let (interest, dividends, gains, state_tax, _) =
        read_all!(interest, dividends, gains, state_tax, other)?;
    Ok((interest + dividends + gains - state_tax).max(Money::ZERO))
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

/// The part of the deduction that the minimum tax allows too.
fn still_itemized(
    itemizes: In<Itemizes>,
    itemized: In<ItemizedDeductions>,
    state_tax: In<StateTaxDeduction>,
) -> Eval<Money> {
    let (itemizes, itemized, state_tax) = read_all!(itemizes, itemized, state_tax)?;
    Ok(if itemizes {
        itemized - state_tax
    } else {
        Money::ZERO
    })
}

// Line 1 takes the deduction off, and line 2a adds back the state taxes in it, or all of it if it is
// the standard one.
#[rule(
    fact = MinimumTaxIncome,
    scope = Return,
    years = 2023..=2024,
    cite = "Form 6251, lines 1 to 4",
)]
fn minimum_tax_income_v2023(
    agi: In<Agi>,
    itemizes: In<Itemizes>,
    itemized: In<ItemizedDeductions>,
    state_tax: In<StateTaxDeduction>,
    business: In<BusinessDeduction>,
    stock: In<IncentiveStock>,
) -> Eval<Money> {
    let ((agi, business, _), itemized) = join(
        read_all!(agi, business, stock),
        still_itemized(itemizes, itemized, state_tax),
    )?;
    Ok(agi - (itemized + business))
}

// In 2025 the deduction for people who are 65 or older doesn't count here either, but the others on
// Schedule 1-A do.
#[rule(
    fact = MinimumTaxIncome,
    scope = Return,
    years = 2025..,
    cite = "Form 6251 (2025), lines 1a to 4",
)]
fn minimum_tax_income_v2025(
    agi: In<Agi>,
    itemizes: In<Itemizes>,
    itemized: In<ItemizedDeductions>,
    state_tax: In<StateTaxDeduction>,
    business: In<BusinessDeduction>,
    temporary: In<TemporaryDeductions>,
    stock: In<IncentiveStock>,
) -> Eval<Money> {
    let ((agi, business, temporary, _), itemized) = join(
        read_all!(agi, business, temporary, stock),
        still_itemized(itemizes, itemized, state_tax),
    )?;
    Ok(agi - (itemized + business + temporary))
}

// The credit for foreign tax lowers lines 8 and 10 by the same amount, so it never changes line 11.
#[rule(
    fact = AlternativeMinimumTax,
    scope = Return,
    years = 2023..,
    cite = "Form 6251, Parts II and III",
)]
#[expect(clippy::too_many_arguments, reason = "one for each number on the form")]
fn alternative_minimum_tax(
    exemption: Param<MinimumTaxExemption>,
    phase_out: Param<MinimumTaxPhaseOutStart>,
    phase_out_rate: Param<MinimumTaxPhaseOutRate>,
    higher_start: Param<MinimumTaxHigherRateStart>,
    rate: Param<MinimumTaxRate>,
    higher_rate: Param<MinimumTaxHigherRate>,
    subtraction: Param<MinimumTaxHigherRateSubtraction>,
    zero_limit: Param<LowerRateZeroLimit>,
    middle_limit: Param<LowerRateMiddleLimit>,
    middle_rate: Param<LowerRateMiddleRate>,
    top_rate: Param<LowerRateTopRate>,
    status: In<FilingStatus>,
    income: In<MinimumTaxIncome>,
    taxable: In<TaxableIncome>,
    lower_rate: In<LowerRateIncome>,
    income_tax: In<IncomeTax>,
) -> Eval<Money> {
    let (income, taxable, lower_rate, income_tax, status) =
        read_all!(income, taxable, lower_rate, income_tax, status)?;
    let (exemption, phase_out, phase_out_rate) = read_all!(exemption, phase_out, phase_out_rate)?;
    let (higher_start, rate, higher_rate, subtraction) =
        read_all!(higher_start, rate, higher_rate, subtraction)?;
    let (zero_limit, middle_limit, middle_rate, top_rate) =
        read_all!(zero_limit, middle_limit, middle_rate, top_rate)?;

    let shrink = dollars((income - phase_out(status)).max(Money::ZERO) * phase_out_rate);
    let exemption = (exemption(status) - shrink).max(Money::ZERO);
    let left = (income - exemption).max(Money::ZERO);
    let ordinary_rates = |amount: Money| {
        if amount <= higher_start(status) {
            dollars(amount * rate)
        } else {
            dollars(amount * higher_rate) - subtraction(status)
        }
    };

    // Part III. With nothing at the lower rates it comes to the same as line 7.
    let ordinary = (taxable - lower_rate).max(Money::ZERO);
    let at_lower = left.min(lower_rate);
    let room_at_zero = (zero_limit(status) - ordinary).max(Money::ZERO);
    let untaxed = room_at_zero.min(at_lower);
    let room = (middle_limit(status) - (room_at_zero + ordinary)).max(Money::ZERO);
    let middle = (at_lower - untaxed).min(room);
    let top = at_lower - (untaxed + middle);
    let split =
        ordinary_rates(left - at_lower) + dollars(middle * middle_rate) + dollars(top * top_rate);
    let tentative = split.min(ordinary_rates(left));
    Ok((tentative - income_tax).max(Money::ZERO))
}

pub const RULES: &[Rule] = &[
    MEDICARE_WAGES,
    ADDITIONAL_MEDICARE_TAX,
    ADDITIONAL_MEDICARE_WITHHELD,
    INVESTMENT_TAX_DEDUCTION,
    NET_INVESTMENT_INCOME,
    NET_INVESTMENT_INCOME_TAX,
    MINIMUM_TAX_INCOME_V2023,
    MINIMUM_TAX_INCOME_V2025,
    ALTERNATIVE_MINIMUM_TAX,
];

#[cfg(test)]
mod tests;
