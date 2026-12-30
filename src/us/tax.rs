//! Income tax and total tax.

use std::num::NonZeroU32;

use super::numbers::{TaxRates, TaxTableLimit};
use super::unhandled::{
    ChildWithInvestmentIncome, Dependents, MarketplaceInsurance, OtherStatus,
    VehicleCreditRepayment,
};
use super::{
    AdditionalMedicareTax, AlternativeMinimumTax, IncomeTax, NetInvestmentIncomeTax,
    NonrefundableCredits, OtherTaxes, TaxableIncome, TotalTax,
};
use crate::engine::{
    Brackets, Eval, In, Money, Param, Return, RoundTo, Rounding, Rule, join, read_all, rule,
};
use crate::facts::FilingStatus;

#[rule(
    fact = IncomeTax,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 16, \
            \"Tax Table or Tax Computation Worksheet\"",
)]
fn income_tax(
    rates: Param<TaxRates>,
    table_limit: Param<TaxTableLimit>,
    taxable: In<TaxableIncome>,
    status: In<FilingStatus>,
    other_status: In<OtherStatus>,
    child: In<ChildWithInvestmentIncome>,
) -> Eval<Money> {
    let (rates, table_limit, taxable, status, ..) =
        read_all!(rates, table_limit, taxable, status, other_status, child)?;
    Ok(tax_on(taxable, rates(status), table_limit))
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
    fact = TotalTax,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, lines 16 to 24",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "each tax, and what stops the return"
)]
fn total_tax(
    income_tax: In<IncomeTax>,
    credits: In<NonrefundableCredits>,
    other: In<OtherTaxes>,
    dependents: In<Dependents>,
    minimum_tax: In<AlternativeMinimumTax>,
    medicare: In<AdditionalMedicareTax>,
    investment: In<NetInvestmentIncomeTax>,
    marketplace: In<MarketplaceInsurance>,
    vehicle: In<VehicleCreditRepayment>,
) -> Eval<Money> {
    let gaps = read_all!(dependents, marketplace, vehicle);
    let taxes = read_all!(
        income_tax,
        credits,
        other,
        minimum_tax,
        medicare,
        investment
    );
    let ((income_tax, credits, other, minimum_tax, medicare, investment), _) = join(taxes, gaps)?;
    let after_credits = (income_tax + minimum_tax - credits).max(Money::ZERO);
    Ok(after_credits + medicare + investment + other)
}

pub const RULES: &[Rule] = &[INCOME_TAX, TOTAL_TAX];

#[cfg(test)]
mod tests;
