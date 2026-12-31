//! Income, up to adjusted gross income.

use super::unhandled::{
    BrieflyHeldDividends, DigitalAssets, ExcessDeferrals, ForeignTrust, LargeForeignAssets,
    SelfEmploymentTax, SpecialDividends, SpecialInterest, SpecialW2Box, SpecialW2Code,
    UnexplainedW2Amount,
};
use super::{
    Agi, CapitalGainDistributions, IncomeWithoutBenefits, IraDistributions, LowerRateIncome,
    OrdinaryDividends, OtherIncome, Pensions, QualifiedDividends, TaxableBenefits, TaxableInterest,
    TotalAdjustments, TotalIncome, TotalWages, Unemployment, Wages,
};
use crate::engine::{Eval, In, List, Money, Return, RoundTo, Rounding, Rule, join, read_all, rule};
use crate::facts::{DividendForms, InterestForms, W2s, dividend_forms, interest_forms, w2s};

// Cents are added first, and only the total is rounded.
#[rule(
    fact = Wages,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 1a; Rounding Off to Whole Dollars",
)]
fn wages(
    forms: List<W2s, w2s::Wages>,
    boxes: In<SpecialW2Box>,
    codes: In<SpecialW2Code>,
    unexplained: In<UnexplainedW2Amount>,
    deferrals: In<ExcessDeferrals>,
) -> Eval<Money> {
    read_all!(boxes, codes, unexplained, deferrals)?;
    Ok(forms
        .sum(w2s::Wages)?
        .round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = TaxableInterest,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 2b; Instructions for Schedule B, Parts I and III",
)]
fn taxable_interest(
    ordinary: List<InterestForms, interest_forms::Interest>,
    us_bonds: List<InterestForms, interest_forms::UsBondInterest>,
    special: In<SpecialInterest>,
    trust: In<ForeignTrust>,
    assets: In<LargeForeignAssets>,
) -> Eval<Money> {
    read_all!(special, trust, assets)?;
    let total =
        ordinary.sum(interest_forms::Interest)? + us_bonds.sum(interest_forms::UsBondInterest)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = OrdinaryDividends,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 3b; Instructions for Schedule B, Parts II and III",
)]
fn ordinary_dividends(
    forms: List<DividendForms, dividend_forms::Ordinary>,
    special: In<SpecialDividends>,
    trust: In<ForeignTrust>,
    assets: In<LargeForeignAssets>,
) -> Eval<Money> {
    read_all!(special, trust, assets)?;
    let total = forms.sum(dividend_forms::Ordinary)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

// Box 1b can include dividends that don't qualify, which stop the return.
#[rule(
    fact = QualifiedDividends,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 3a",
)]
fn qualified_dividends(
    forms: List<DividendForms, dividend_forms::Qualified>,
    special: In<SpecialDividends>,
    briefly_held: In<BrieflyHeldDividends>,
) -> Eval<Money> {
    read_all!(special, briefly_held)?;
    let total = forms.sum(dividend_forms::Qualified)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

// Schedule D isn't needed, because sales, old losses and boxes 2b to 2d stop the return.
#[rule(
    fact = CapitalGainDistributions,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 7 (line 7a in 2025), Exception 1",
)]
fn capital_gain_distributions(
    forms: List<DividendForms, dividend_forms::CapitalGain>,
    special: In<SpecialDividends>,
    other: In<OtherIncome>,
) -> Eval<Money> {
    read_all!(special, other)?;
    let total = forms.sum(dividend_forms::CapitalGain)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = LowerRateIncome,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 16, \
            \"Qualified Dividends and Capital Gain Tax Worksheet\", line 4",
)]
fn lower_rate_income(
    qualified: In<QualifiedDividends>,
    gains: In<CapitalGainDistributions>,
) -> Eval<Money> {
    let (qualified, gains) = read_all!(qualified, gains)?;
    Ok(qualified + gains)
}

// Everything on line 9 but Social Security, whose taxable part depends on the rest.
#[rule(
    fact = IncomeWithoutBenefits,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, lines 1z to 5b, 7 and 8",
)]
#[expect(clippy::too_many_arguments, reason = "one for each line that is added")]
fn income_without_benefits(
    wages: In<TotalWages>,
    interest: In<TaxableInterest>,
    dividends: In<OrdinaryDividends>,
    iras: In<IraDistributions>,
    pensions: In<Pensions>,
    gains: In<CapitalGainDistributions>,
    unemployment: In<Unemployment>,
    other: In<OtherIncome>,
) -> Eval<Money> {
    let ((wages, interest, dividends, unemployment), (iras, pensions, gains, other)) = join(
        read_all!(wages, interest, dividends, unemployment),
        read_all!(iras, pensions, gains, other),
    )?;
    Ok(wages + interest + dividends + iras + pensions + gains + unemployment + other)
}

#[rule(
    fact = TotalIncome,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, line 9",
)]
fn total_income(
    others: In<IncomeWithoutBenefits>,
    benefits: In<TaxableBenefits>,
    digital_assets: In<DigitalAssets>,
) -> Eval<Money> {
    let (others, benefits, _) = read_all!(others, benefits, digital_assets)?;
    Ok(others + benefits)
}

#[rule(
    fact = Agi,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, line 11 (line 11a in 2025)",
)]
// Half of self-employment tax would be an adjustment, so it stops here and not at the tax.
fn agi(
    income: In<TotalIncome>,
    adjustments: In<TotalAdjustments>,
    self_employment: In<SelfEmploymentTax>,
) -> Eval<Money> {
    let (income, adjustments, _) = read_all!(income, adjustments, self_employment)?;
    Ok(income - adjustments)
}

pub const RULES: &[Rule] = &[
    WAGES,
    TAXABLE_INTEREST,
    ORDINARY_DIVIDENDS,
    QUALIFIED_DIVIDENDS,
    CAPITAL_GAIN_DISTRIBUTIONS,
    LOWER_RATE_INCOME,
    INCOME_WITHOUT_BENEFITS,
    TOTAL_INCOME,
    AGI,
];
