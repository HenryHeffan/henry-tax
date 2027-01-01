//! Massachusetts tax and the credits that lower it.

use std::num::NonZeroU32;

use super::numbers::{
    LimitedCreditLimit, LimitedCreditLimitEach, LimitedCreditRate, NoTaxLimit, NoTaxLimitEach,
    TaxRate, TaxTableLimit,
};
use super::unhandled::{
    MixedInsurance, NotInsuredAllYear, OtherCredits, OtherState, Surtax, UseTax, YoungFiler,
};
use super::{
    Agi, BankInterest, Dependents, ExemptionsOnGains, ExemptionsOnInterest, GainsTax, Income,
    IncomeAfterExemptions, IncomeTax, InterestAndDividends, LimitedIncomeCredit, NoTaxStatus,
    OtherJurisdictionCredit, TaxAfterCredits, TaxBeforeCredits, TaxableIncome, TaxedBankInterest,
    TaxedGains, TaxedInterestAndDividends, TotalTax,
};
use crate::engine::{Eval, In, Money, Param, Return, RoundTo, Rounding, Rule, read_all, rule};
use crate::facts::FilingStatus;
use crate::us;
use crate::us::unhandled::OtherStatus;

#[rule(
    fact = TaxedInterestAndDividends,
    scope = Return,
    years = 2023..,
    cite = "Schedule B, lines 36 to 38",
)]
fn taxed_interest_and_dividends(
    interest: In<InterestAndDividends>,
    exemptions: In<ExemptionsOnInterest>,
) -> Eval<Money> {
    let (interest, exemptions) = read_all!(interest, exemptions)?;
    Ok((interest - exemptions).max(Money::ZERO))
}

// The only gains we handle are the ones that funds pay out.
#[rule(
    fact = TaxedGains,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Schedule D, line 6; Schedule D, lines 6 to 21",
)]
fn taxed_gains(
    gains: In<us::CapitalGainDistributions>,
    exemptions: In<ExemptionsOnGains>,
) -> Eval<Money> {
    let (gains, exemptions) = read_all!(gains, exemptions)?;
    Ok((gains - exemptions).max(Money::ZERO))
}

#[rule(
    fact = TaxableIncome,
    scope = Return,
    years = 2023..,
    cite = "Form 1, line 21",
)]
fn taxable_income(
    income: In<IncomeAfterExemptions>,
    interest: In<TaxedInterestAndDividends>,
) -> Eval<Money> {
    let (income, interest) = read_all!(income, interest)?;
    Ok(income + interest)
}

#[rule(
    fact = IncomeTax,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 22, and Massachusetts Income Tax Table at the 5.0% Rate",
)]
fn income_tax(
    rate: Param<TaxRate>,
    table_limit: Param<TaxTableLimit>,
    taxable: In<TaxableIncome>,
) -> Eval<Money> {
    let (rate, table_limit, taxable) = read_all!(rate, table_limit, taxable)?;
    let taxed = if taxable <= table_limit {
        middle_of_row(taxable)
    } else {
        taxable
    };
    Ok((taxed * rate).round(RoundTo::Dollar, Rounding::HalfUp))
}

/// The middle of a row in the printed table, whose tax is the tax on that. Rows are $50 wide, and
/// each includes the amount it ends with but not the one it starts from. The first starts at $10,
/// and has the tax on the middle of $0 to $50.
fn middle_of_row(taxable: Money) -> Money {
    const FIFTY: RoundTo = RoundTo::Dollars(NonZeroU32::MIN.saturating_add(49));
    if taxable < Money::dollars(10) {
        Money::ZERO
    } else {
        taxable.round(FIFTY, Rounding::Up) - Money::dollars(25)
    }
}

#[rule(
    fact = GainsTax,
    scope = Return,
    years = 2023..,
    cite = "Schedule D, line 22; Form 1, line 24",
)]
fn gains_tax(rate: Param<TaxRate>, gains: In<TaxedGains>) -> Eval<Money> {
    let (rate, gains) = read_all!(rate, gains)?;
    Ok((gains * rate).round(RoundTo::Dollar, Rounding::HalfUp))
}

// Three of the deductions lower it. Line 4 of the worksheet, in 2023, adds back the interest that
// isn't taxed.
#[rule(
    fact = Agi,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 27, Massachusetts AGI Worksheet",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each number on the worksheet"
)]
fn agi(
    income: In<Income>,
    penalty: In<us::EarlyWithdrawalPenalty>,
    hsa: In<us::HsaDeduction>,
    excess_hsa: In<us::unhandled::ExcessHsa>,
    student_loans: In<us::StudentLoanDeduction>,
    banks: In<BankInterest>,
    taxed_banks: In<TaxedBankInterest>,
    interest: In<InterestAndDividends>,
    gains: In<us::CapitalGainDistributions>,
) -> Eval<Money> {
    let (income, penalty, hsa, _, student_loans) =
        read_all!(income, penalty, hsa, excess_hsa, student_loans)?;
    let (banks, taxed_banks, interest, gains) = read_all!(banks, taxed_banks, interest, gains)?;
    let income = (income - penalty - hsa - student_loans).max(Money::ZERO);
    Ok(income + (banks - taxed_banks) + interest + gains)
}

/// What dependents add to a limit. They add nothing for a single filer, who can have some too.
fn for_dependents(status: FilingStatus, each: Money, dependents: u32) -> Money {
    if status == FilingStatus::Single {
        Money::ZERO
    } else {
        each.times(dependents)
    }
}

#[rule(
    fact = NoTaxStatus,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 27",
)]
fn no_tax_status(
    limit: Param<NoTaxLimit>,
    each: Param<NoTaxLimitEach>,
    status: In<FilingStatus>,
    dependents: In<Dependents>,
    agi: In<Agi>,
    other_status: In<OtherStatus>,
) -> Eval<bool> {
    let (each, status, dependents, agi, _) =
        read_all!(each, status, dependents, agi, other_status)?;
    Ok(agi <= limit.get()?(status) + for_dependents(status, each, dependents))
}

// Gains taxed at other rates, credits taken back and installment sales are kinds of income that the
// federal return stops for.
#[rule(
    fact = TaxBeforeCredits,
    scope = Return,
    years = 2023..,
    cite = "Form 1, lines 22 to 28; Form 1 Instructions, line 27",
)]
fn tax_before_credits(
    no_tax: In<NoTaxStatus>,
    income: In<IncomeTax>,
    gains: In<GainsTax>,
    surtax: In<Surtax>,
) -> Eval<Money> {
    let (no_tax, income, gains, _) = read_all!(no_tax, income, gains, surtax)?;
    Ok(if no_tax { Money::ZERO } else { income + gains })
}

// The worksheet's cents are only rounded at the end.
#[rule(
    fact = LimitedIncomeCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 27, Limited Income Credit, and line 29 worksheet",
)]
#[expect(clippy::too_many_arguments, reason = "the numbers for each status")]
fn limited_income_credit(
    no_tax: Param<NoTaxLimit>,
    no_tax_each: Param<NoTaxLimitEach>,
    limit: Param<LimitedCreditLimit>,
    limit_each: Param<LimitedCreditLimitEach>,
    rate: Param<LimitedCreditRate>,
    status: In<FilingStatus>,
    dependents: In<Dependents>,
    agi: In<Agi>,
    tax: In<TaxBeforeCredits>,
    other_status: In<OtherStatus>,
) -> Eval<Money> {
    let (no_tax_each, limit_each, rate) = read_all!(no_tax_each, limit_each, rate)?;
    let (status, dependents, agi, tax, _) = read_all!(status, dependents, agi, tax, other_status)?;
    let no_tax = no_tax.get()?(status) + for_dependents(status, no_tax_each, dependents);
    let limit = limit.get()?(status) + for_dependents(status, limit_each, dependents);
    if agi <= no_tax || agi > limit {
        return Ok(Money::ZERO);
    }
    let most_tax = ((agi - no_tax) * rate).round(RoundTo::Cent, Rounding::HalfUp);
    Ok((tax - most_tax)
        .max(Money::ZERO)
        .round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = TaxAfterCredits,
    scope = Return,
    years = 2023..,
    cite = "Form 1, lines 29 to 32",
)]
fn tax_after_credits(
    tax: In<TaxBeforeCredits>,
    limited: In<LimitedIncomeCredit>,
    elsewhere: In<OtherJurisdictionCredit>,
    other_state: In<OtherState>,
    other: In<OtherCredits>,
) -> Eval<Money> {
    let (tax, limited, elsewhere, ..) = read_all!(tax, limited, elsewhere, other_state, other)?;
    Ok((tax - limited - elsewhere).max(Money::ZERO))
}

// We leave line 33, for gifts to funds that the state runs, at zero.
#[rule(
    fact = TotalTax,
    scope = Return,
    years = 2023..,
    cite = "Form 1, lines 32 to 37",
)]
fn total_tax(
    tax: In<TaxAfterCredits>,
    use_tax: In<UseTax>,
    insurance: In<NotInsuredAllYear>,
    mixed: In<MixedInsurance>,
    young: In<YoungFiler>,
) -> Eval<Money> {
    let (tax, ..) = read_all!(tax, use_tax, insurance, mixed, young)?;
    Ok(tax)
}

pub const RULES: &[Rule] = &[
    TAXED_INTEREST_AND_DIVIDENDS,
    TAXED_GAINS,
    TAXABLE_INCOME,
    INCOME_TAX,
    GAINS_TAX,
    AGI,
    NO_TAX_STATUS,
    TAX_BEFORE_CREDITS,
    LIMITED_INCOME_CREDIT,
    TAX_AFTER_CREDITS,
    TOTAL_TAX,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_of_the_table_include_the_amount_they_end_with() {
        for (taxable, cents) in [
            (0, 0),
            (9, 0),
            (10, 2_500),
            (50, 2_500),
            (51, 7_500),
            (100, 7_500),
            (101, 12_500),
            (24_000, 2_397_500),
        ] {
            let middle = middle_of_row(Money::dollars(taxable));
            assert_eq!(middle, Money::cents(cents), "{taxable}");
        }
    }
}
