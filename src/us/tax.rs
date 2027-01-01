//! Income tax and total tax.

use std::num::NonZeroU32;

use super::numbers::{
    LowerRateMiddleLimit, LowerRateMiddleRate, LowerRateTopRate, LowerRateZeroLimit, TaxRates,
    TaxTableLimit,
};
use super::unhandled::{
    ChildWithInvestmentIncome, ForeignTax, ItemizingMightHelp, LargeForeignAssets,
    MarketplaceInsurance, OtherStatus, SingleWithChildren, VehicleCreditRepayment,
};
use super::{
    AdditionalMedicareTax, AlternativeMinimumTax, CareCredit, ChildCredits, EarlyWithdrawalTax,
    EducationCredits, ForeignTaxCredit, IncomeTax, LowerRateIncome, NetInvestmentIncomeTax,
    NonrefundableCredits, OtherTaxes, SavingsCredit, Schedule3Credits, SelfEmploymentTax,
    TaxAfterCredits, TaxBeforeCredits, TaxableIncome, TotalNonrefundableCredits, TotalOtherTaxes,
    TotalTax,
};
use crate::engine::{
    Brackets, Eval, ExactAmount, In, List, Money, Param, Return, RoundTo, Rounding, Rule, join,
    read_all, rule,
};
use crate::facts::{
    DividendForms, FilingStatus, HadForeignAccount, MustReportForeignAccounts, dividend_forms,
};

#[rule(
    fact = IncomeTax,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 16, \
            \"Tax Table or Tax Computation Worksheet\" and \
            \"Qualified Dividends and Capital Gain Tax Worksheet\"",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each number on the worksheet"
)]
fn income_tax(
    rates: Param<TaxRates>,
    table_limit: Param<TaxTableLimit>,
    zero_limit: Param<LowerRateZeroLimit>,
    middle_limit: Param<LowerRateMiddleLimit>,
    middle_rate: Param<LowerRateMiddleRate>,
    top_rate: Param<LowerRateTopRate>,
    taxable: In<TaxableIncome>,
    lower_rate: In<LowerRateIncome>,
    status: In<FilingStatus>,
    other_status: In<OtherStatus>,
    child: In<ChildWithInvestmentIncome>,
) -> Eval<Money> {
    let (rates, table_limit, zero_limit, middle_limit, middle_rate, top_rate) = read_all!(
        rates,
        table_limit,
        zero_limit,
        middle_limit,
        middle_rate,
        top_rate
    )?;
    let (taxable, lower_rate, status, ..) =
        read_all!(taxable, lower_rate, status, other_status, child)?;
    let tax = |amount| tax_on(amount, rates(status), table_limit);
    let round = |amount: ExactAmount| amount.round(RoundTo::Dollar, Rounding::HalfUp);

    // The worksheet, in its order. With nothing at the lower rates it comes to the ordinary tax.
    let ordinary = (taxable - lower_rate).max(Money::ZERO);
    let below = taxable.min(zero_limit(status));
    let untaxed = below - ordinary.min(below);
    let lower_rate = lower_rate.min(taxable);
    let room = (taxable.min(middle_limit(status)) - (ordinary + untaxed)).max(Money::ZERO);
    let middle = (lower_rate - untaxed).min(room);
    let top = lower_rate - (untaxed + middle);
    let total = round(middle * middle_rate) + round(top * top_rate) + tax(ordinary);
    Ok(total.min(tax(taxable)))
}

/// Below the limit this is what the printed table shows: the tax on the middle of its row.
fn tax_on(taxable: Money, rates: Brackets, table_limit: Money) -> Money {
    let amount = if taxable < table_limit {
        middle_of_row(taxable)
    } else {
        taxable
    };
    rates.tax(amount).round(RoundTo::Dollar, Rounding::HalfUp)
}

/// The middle of a row in the tax table. Rows are $50 wide, narrowing to $25 below $3,000. The
/// first three are $0 to $5, $5 to $15 and $15 to $25.
fn middle_of_row(taxable: Money) -> Money {
    const TWENTY_FIVE: RoundTo = RoundTo::Dollars(NonZeroU32::MIN.saturating_add(24));
    const FIFTY: RoundTo = RoundTo::Dollars(NonZeroU32::MIN.saturating_add(49));
    if taxable < Money::dollars(5) {
        Money::cents(250)
    } else if taxable < Money::dollars(15) {
        Money::dollars(10)
    } else if taxable < Money::dollars(25) {
        Money::dollars(20)
    } else if taxable < Money::dollars(3_000) {
        taxable.round(TWENTY_FIVE, Rounding::Down) + Money::cents(1_250)
    } else {
        taxable.round(FIFTY, Rounding::Down) + Money::dollars(25)
    }
}

#[rule(
    fact = ForeignTaxCredit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 3, line 1",
)]
fn foreign_tax_credit(
    paid: List<DividendForms, dividend_forms::ForeignTax>,
    needs_form: In<ForeignTax>,
    income_tax: In<IncomeTax>,
) -> Eval<Money> {
    let paid = paid.sum(dividend_forms::ForeignTax)?;
    let (_, income_tax) = read_all!(needs_form, income_tax)?;
    Ok(paid
        .round(RoundTo::Dollar, Rounding::HalfUp)
        .min(income_tax))
}

// Schedule 2, line 3, is only the minimum tax. What could be added to it stops the return.
#[rule(
    fact = TaxBeforeCredits,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, lines 16 to 18",
)]
fn tax_before_credits(
    income_tax: In<IncomeTax>,
    minimum_tax: In<AlternativeMinimumTax>,
    marketplace: In<MarketplaceInsurance>,
    vehicle: In<VehicleCreditRepayment>,
) -> Eval<Money> {
    let (income_tax, minimum_tax, ..) = read_all!(income_tax, minimum_tax, marketplace, vehicle)?;
    Ok(income_tax + minimum_tax)
}

#[rule(
    fact = Schedule3Credits,
    scope = Return,
    years = 2023..,
    cite = "Schedule 3 (Form 1040), line 8",
)]
fn schedule_3_credits(
    foreign: In<ForeignTaxCredit>,
    care: In<CareCredit>,
    education: In<EducationCredits>,
    savings: In<SavingsCredit>,
    credits: In<NonrefundableCredits>,
) -> Eval<Money> {
    let (foreign, care, education, savings, credits) =
        read_all!(foreign, care, education, savings, credits)?;
    Ok(foreign + care + education + savings + credits)
}

#[rule(
    fact = TotalNonrefundableCredits,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, lines 19 to 21",
)]
fn total_nonrefundable_credits(
    credits: In<Schedule3Credits>,
    children: In<ChildCredits>,
    single: In<SingleWithChildren>,
) -> Eval<Money> {
    let (credits, children, _) = read_all!(credits, children, single)?;
    Ok(credits + children)
}

#[rule(
    fact = TaxAfterCredits,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, line 22",
)]
fn tax_after_credits(
    tax: In<TaxBeforeCredits>,
    credits: In<TotalNonrefundableCredits>,
) -> Eval<Money> {
    let (tax, credits) = read_all!(tax, credits)?;
    Ok((tax - credits).max(Money::ZERO))
}

#[rule(
    fact = TotalOtherTaxes,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, line 23; Schedule 2 (Form 1040), Part II",
)]
fn total_other_taxes(
    medicare: In<AdditionalMedicareTax>,
    investment: In<NetInvestmentIncomeTax>,
    early: In<EarlyWithdrawalTax>,
    business: In<SelfEmploymentTax>,
    other: In<OtherTaxes>,
) -> Eval<Money> {
    let (medicare, investment, early, business, other) =
        read_all!(medicare, investment, early, business, other)?;
    Ok(medicare + investment + early + business + other)
}

#[rule(
    fact = TotalTax,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, line 24",
)]
fn total_tax(
    after_credits: In<TaxAfterCredits>,
    others: In<TotalOtherTaxes>,
    itemizing: In<ItemizingMightHelp>,
    abroad: In<LargeForeignAssets>,
    accounts: In<HadForeignAccount>,
    reported: In<MustReportForeignAccounts>,
) -> Eval<Money> {
    // An account abroad changes no amount, but Schedule B (Part III) has to say if there is one and
    // if it must be reported, so nobody's return is finished without those answers.
    let declared = accounts.get().and_then(|some| {
        if some {
            reported.get()?;
        }
        Ok(())
    });
    let ((after_credits, others, ..), ()) = join(
        read_all!(after_credits, others, itemizing, abroad),
        declared,
    )?;
    Ok(after_credits + others)
}

pub const RULES: &[Rule] = &[
    INCOME_TAX,
    FOREIGN_TAX_CREDIT,
    TAX_BEFORE_CREDITS,
    SCHEDULE_3_CREDITS,
    TOTAL_NONREFUNDABLE_CREDITS,
    TAX_AFTER_CREDITS,
    TOTAL_OTHER_TAXES,
    TOTAL_TAX,
];

#[cfg(test)]
mod tests;
