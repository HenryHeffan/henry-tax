//! Taxes that start at higher incomes: Forms 6251, 8959 and 8960.

use super::numbers::{
    AdditionalMedicareTaxRate, AdditionalMedicareTaxThreshold, LowerRateMiddleLimit,
    LowerRateMiddleRate, LowerRateTopRate, LowerRateZeroLimit, MedicareTaxRate,
    MedicareWithholdingThreshold, MinimumTaxExemption, MinimumTaxHigherRate,
    MinimumTaxHigherRateStart, MinimumTaxHigherRateSubtraction, MinimumTaxPhaseOutRate,
    MinimumTaxPhaseOutStart, MinimumTaxRate, NetInvestmentIncomeTaxRate,
    NetInvestmentIncomeTaxThreshold,
};
use super::unhandled::{self, IncentiveStock, OtherStatus, UnexplainedW2Amount};
use super::{
    AdditionalMedicareTax, AdditionalMedicareTaxOnSelfEmployment, AdditionalMedicareTaxOnWages,
    AdditionalMedicareWithheld, Agi, AgiOverInvestmentTaxLimit, AlternativeMinimumTax,
    BusinessDeduction, CapitalGain, EarlyWithdrawalPenalty, IncomeTax, InvestmentDeductions,
    InvestmentIncome, InvestmentTaxAgiLimit, InvestmentTaxDeduction, ItemizedDeductions, Itemizes,
    LowerRateIncome, MedicareLimitLeft, MedicareSelfEmployment, MedicareSelfEmploymentOverLimit,
    MedicareWages, MedicareWagesLimit, MedicareWagesOverLimit, MedicareWithheld,
    MinimumTaxBeforeRegularTax, MinimumTaxIncome, NetInvestmentIncome, NetInvestmentIncomeTax,
    OrdinaryDividends, OtherIncome, PropertyTaxPaid, RegularMedicareTax, StateIncomeTaxPaid,
    StateTaxDeduction, TaxableIncome, TaxableInterest, TaxedInvestmentIncome, TemporaryDeductions,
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

// Tips an employer didn't hear about and railroad pay all stop the return.
#[rule(
    fact = MedicareWages,
    scope = Return,
    years = 2023..,
    cite = "Form 8959, lines 1 to 4",
)]
fn medicare_wages(
    wages: List<W2s, w2s::MedicareWages>,
    unexplained: In<UnexplainedW2Amount>,
) -> Eval<Money> {
    let (wages, _) = join(wages.sum(w2s::MedicareWages), unexplained.get())?;
    Ok(wages.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = MedicareWagesLimit,
    scope = Return,
    years = 2023..,
    cite = "Form 8959, line 5",
)]
fn medicare_wages_limit(
    limit: Param<AdditionalMedicareTaxThreshold>,
    status: In<FilingStatus>,
    other_status: In<OtherStatus>,
) -> Eval<Money> {
    let (limit, status, _) = read_all!(limit, status, other_status)?;
    Ok(limit(status))
}

#[rule(
    fact = MedicareWagesOverLimit,
    scope = Return,
    years = 2023..,
    cite = "Form 8959, line 6",
)]
fn medicare_wages_over_limit(
    wages: In<MedicareWages>,
    limit: In<MedicareWagesLimit>,
) -> Eval<Money> {
    let (wages, limit) = read_all!(wages, limit)?;
    Ok((wages - limit).max(Money::ZERO))
}

#[rule(
    fact = AdditionalMedicareTaxOnWages,
    scope = Return,
    years = 2023..,
    cite = "Form 8959, line 7",
)]
fn additional_medicare_tax_on_wages(
    rate: Param<AdditionalMedicareTaxRate>,
    over: In<MedicareWagesOverLimit>,
) -> Eval<Money> {
    let (rate, over) = read_all!(rate, over)?;
    Ok(dollars(over * rate))
}

#[rule(
    fact = MedicareSelfEmployment,
    scope = Return,
    years = 2023..,
    cite = "Form 8959, line 8",
)]
fn medicare_self_employment(people: List<Person, person::TaxedSelfEmployment>) -> Eval<Money> {
    people.sum(person::TaxedSelfEmployment)
}

#[rule(
    fact = MedicareLimitLeft,
    scope = Return,
    years = 2023..,
    cite = "Form 8959, lines 9 to 11",
)]
fn medicare_limit_left(wages: In<MedicareWages>, limit: In<MedicareWagesLimit>) -> Eval<Money> {
    let (wages, limit) = read_all!(wages, limit)?;
    Ok((limit - wages).max(Money::ZERO))
}

#[rule(
    fact = MedicareSelfEmploymentOverLimit,
    scope = Return,
    years = 2023..,
    cite = "Form 8959, line 12",
)]
fn medicare_self_employment_over_limit(
    business: In<MedicareSelfEmployment>,
    left: In<MedicareLimitLeft>,
) -> Eval<Money> {
    let (business, left) = read_all!(business, left)?;
    Ok((business - left).max(Money::ZERO))
}

#[rule(
    fact = AdditionalMedicareTaxOnSelfEmployment,
    scope = Return,
    years = 2023..,
    cite = "Form 8959, line 13",
)]
fn additional_medicare_tax_on_self_employment(
    rate: Param<AdditionalMedicareTaxRate>,
    over: In<MedicareSelfEmploymentOverLimit>,
) -> Eval<Money> {
    let (rate, over) = read_all!(rate, over)?;
    Ok(dollars(over * rate))
}

#[rule(
    fact = AdditionalMedicareTax,
    scope = Return,
    years = 2023..,
    cite = "Form 8959, line 18",
)]
fn additional_medicare_tax(
    wages: In<AdditionalMedicareTaxOnWages>,
    business: In<AdditionalMedicareTaxOnSelfEmployment>,
    church: In<unhandled::SelfEmploymentTax>,
) -> Eval<Money> {
    let (wages, business, _) = read_all!(wages, business, church)?;
    Ok(wages + business)
}

#[rule(
    fact = person::MedicareWages,
    scope = Person,
    years = 2023..,
    cite = "Form 8959, line 1",
)]
fn medicare_wages_of_one(wages: List<W2s, w2s::MedicareWages>) -> Eval<Money> {
    wages.sum(w2s::MedicareWages)
}

#[rule(
    fact = MedicareWithheld,
    scope = Return,
    years = 2023..,
    cite = "Form 8959, line 19",
)]
fn medicare_withheld(withheld: List<W2s, w2s::MedicareWithheld>) -> Eval<Money> {
    let total = withheld.sum(w2s::MedicareWithheld)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = RegularMedicareTax,
    scope = Return,
    years = 2023..,
    cite = "Form 8959, lines 20 and 21",
)]
fn regular_medicare_tax(rate: Param<MedicareTaxRate>, wages: In<MedicareWages>) -> Eval<Money> {
    let (rate, wages) = read_all!(rate, wages)?;
    Ok(dollars(wages * rate))
}

// An employer withholds the extra tax once it has paid one person over $200,000, which can be on
// more than one W-2. Otherwise the form is only filed when the total is over the limit. Without
// it, a few cents too many in box 6 don't count.
#[rule(
    fact = AdditionalMedicareWithheld,
    scope = Return,
    years = 2023..,
    cite = "Form 8959, lines 22 to 24; Instructions for Form 8959, Who Must File",
)]
fn additional_medicare_withheld(
    one_job: Param<MedicareWithholdingThreshold>,
    over: In<MedicareWagesOverLimit>,
    people: List<Person, person::MedicareWages>,
    withheld: In<MedicareWithheld>,
    regular: In<RegularMedicareTax>,
) -> Eval<Money> {
    let ((one_job, over), most) = join(
        read_all!(one_job, over),
        people.largest(person::MedicareWages),
    )?;
    if over == Money::ZERO && most.is_none_or(|most| most <= one_job) {
        return Ok(Money::ZERO);
    }
    let (withheld, regular) = read_all!(withheld, regular)?;
    Ok((withheld - regular).max(Money::ZERO))
}

// Payments from IRAs and plans at work aren't investment income. An annuity someone bought is, but
// its code D stops the return.
#[rule(
    fact = InvestmentIncome,
    scope = Return,
    years = 2023..,
    cite = "Form 8960, lines 1 to 8",
)]
fn investment_income(
    interest: In<TaxableInterest>,
    dividends: In<OrdinaryDividends>,
    gains: In<CapitalGain>,
    other: In<OtherIncome>,
) -> Eval<Money> {
    let (interest, dividends, gains, _) = read_all!(interest, dividends, gains, other)?;
    Ok(interest + dividends + gains)
}

// Any reasonable method may be used to find the part of the state tax that is for investment income.
// We use its share of AGI, and the income tax's share of the state and local taxes if those are
// limited.
#[rule(
    fact = InvestmentTaxDeduction,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8960, line 9b, and Reasonable method allocations",
)]
fn investment_tax_deduction(
    income: In<InvestmentIncome>,
    agi: In<Agi>,
    itemizes: In<Itemizes>,
    deducted: In<StateTaxDeduction>,
    income_tax: In<StateIncomeTaxPaid>,
    property_tax: In<PropertyTaxPaid>,
) -> Eval<Money> {
    let (income, agi, itemizes, deducted, income_tax, property_tax) =
        read_all!(income, agi, itemizes, deducted, income_tax, property_tax)?;
    let share = |part: Money, whole| Rate::ratio(part, whole, 4, Rounding::HalfUp);
    // A loss leaves no income to share the tax with.
    let investment = share(income.min(agi).max(Money::ZERO), agi);
    let income_tax_share = share(income_tax, income_tax + property_tax);
    Ok(match (itemizes, investment, income_tax_share) {
        (true, Some(investment), Some(income_tax_share)) => {
            dollars(dollars(deducted * income_tax_share) * investment)
        }
        _ => Money::ZERO,
    })
}

#[rule(
    fact = InvestmentDeductions,
    scope = Return,
    years = 2023..,
    cite = "Form 8960, line 11; Instructions for Form 8960, line 10, \"Early withdrawal penalty\"",
)]
fn investment_deductions(
    state_tax: In<InvestmentTaxDeduction>,
    penalty: In<EarlyWithdrawalPenalty>,
) -> Eval<Money> {
    let (state_tax, penalty) = read_all!(state_tax, penalty)?;
    Ok(state_tax + penalty)
}

#[rule(
    fact = NetInvestmentIncome,
    scope = Return,
    years = 2023..,
    cite = "Form 8960, line 12",
)]
fn net_investment_income(
    income: In<InvestmentIncome>,
    deductions: In<InvestmentDeductions>,
) -> Eval<Money> {
    let (income, deductions) = read_all!(income, deductions)?;
    Ok((income - deductions).max(Money::ZERO))
}

#[rule(
    fact = InvestmentTaxAgiLimit,
    scope = Return,
    years = 2023..,
    cite = "Form 8960, line 14",
)]
fn investment_tax_agi_limit(
    limit: Param<NetInvestmentIncomeTaxThreshold>,
    status: In<FilingStatus>,
    other_status: In<OtherStatus>,
) -> Eval<Money> {
    let (limit, status, _) = read_all!(limit, status, other_status)?;
    Ok(limit(status))
}

// The income here is AGI, because the return stops for income earned abroad.
#[rule(
    fact = AgiOverInvestmentTaxLimit,
    scope = Return,
    years = 2023..,
    cite = "Form 8960, lines 13 to 15",
)]
fn agi_over_investment_tax_limit(agi: In<Agi>, limit: In<InvestmentTaxAgiLimit>) -> Eval<Money> {
    let (agi, limit) = read_all!(agi, limit)?;
    Ok((agi - limit).max(Money::ZERO))
}

#[rule(
    fact = TaxedInvestmentIncome,
    scope = Return,
    years = 2023..,
    cite = "Form 8960, line 16",
)]
fn taxed_investment_income(
    net: In<NetInvestmentIncome>,
    over: In<AgiOverInvestmentTaxLimit>,
) -> Eval<Money> {
    let (net, over) = read_all!(net, over)?;
    Ok(net.min(over))
}

#[rule(
    fact = NetInvestmentIncomeTax,
    scope = Return,
    years = 2023..,
    cite = "Form 8960, line 17",
)]
fn net_investment_income_tax(
    rate: Param<NetInvestmentIncomeTaxRate>,
    income: In<TaxedInvestmentIncome>,
) -> Eval<Money> {
    let (rate, income) = read_all!(rate, income)?;
    Ok(dollars(income * rate))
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

#[rule(
    fact = MinimumTaxBeforeRegularTax,
    scope = Return,
    years = 2023..,
    cite = "Form 6251, lines 5 to 7, and Part III",
)]
#[expect(clippy::too_many_arguments, reason = "one for each number on the form")]
fn minimum_tax_before_regular_tax(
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
) -> Eval<Money> {
    let (income, taxable, lower_rate, status) = read_all!(income, taxable, lower_rate, status)?;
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
    Ok(split.min(ordinary_rates(left)))
}

// The credit for foreign tax lowers lines 8 and 10 by the same amount, so it never changes line 11.
#[rule(
    fact = AlternativeMinimumTax,
    scope = Return,
    years = 2023..,
    cite = "Form 6251, lines 7 to 11",
)]
fn alternative_minimum_tax(
    minimum: In<MinimumTaxBeforeRegularTax>,
    income_tax: In<IncomeTax>,
) -> Eval<Money> {
    let (minimum, income_tax) = read_all!(minimum, income_tax)?;
    Ok((minimum - income_tax).max(Money::ZERO))
}

pub const RULES: &[Rule] = &[
    MEDICARE_WAGES,
    MEDICARE_WAGES_LIMIT,
    MEDICARE_WAGES_OVER_LIMIT,
    ADDITIONAL_MEDICARE_TAX_ON_WAGES,
    MEDICARE_SELF_EMPLOYMENT,
    MEDICARE_LIMIT_LEFT,
    MEDICARE_SELF_EMPLOYMENT_OVER_LIMIT,
    ADDITIONAL_MEDICARE_TAX_ON_SELF_EMPLOYMENT,
    ADDITIONAL_MEDICARE_TAX,
    MEDICARE_WAGES_OF_ONE,
    MEDICARE_WITHHELD,
    REGULAR_MEDICARE_TAX,
    ADDITIONAL_MEDICARE_WITHHELD,
    INVESTMENT_INCOME,
    INVESTMENT_TAX_DEDUCTION,
    INVESTMENT_DEDUCTIONS,
    NET_INVESTMENT_INCOME,
    INVESTMENT_TAX_AGI_LIMIT,
    AGI_OVER_INVESTMENT_TAX_LIMIT,
    TAXED_INVESTMENT_INCOME,
    NET_INVESTMENT_INCOME_TAX,
    MINIMUM_TAX_INCOME_V2023,
    MINIMUM_TAX_INCOME_V2025,
    MINIMUM_TAX_BEFORE_REGULAR_TAX,
    ALTERNATIVE_MINIMUM_TAX,
];

#[cfg(test)]
mod tests;
