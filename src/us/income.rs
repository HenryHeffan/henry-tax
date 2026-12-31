//! Income, up to adjusted gross income.

use super::unhandled::{
    BrieflyHeldDividends, DigitalAssets, ExcessDeferrals, ForeignFundOrCompany, ForeignTrust,
    SelfEmploymentTax, SpecialDividends, SpecialInterest, SpecialW2Box, SpecialW2Code,
    UnexplainedW2Amount,
};
use super::{
    Agi, BusinessIncome, CapitalGain, IncomeWithoutBenefits, IraDistributions, LongTermGain,
    LowerRateIncome, OrdinaryDividends, OtherIncome, OverallGain, Pensions, QualifiedDividends,
    TaxableBenefits, TaxableInterest, TotalAdjustments, TotalIncome, TotalWages, Unemployment,
    Wages,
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
) -> Eval<Money> {
    read_all!(special, trust)?;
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
    fund: In<ForeignFundOrCompany>,
) -> Eval<Money> {
    read_all!(special, trust, fund)?;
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

#[rule(
    fact = LowerRateIncome,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 16, \
            \"Qualified Dividends and Capital Gain Tax Worksheet\", lines 2 to 4; \
            Schedule D (Form 1040), lines 15 to 17",
)]
fn lower_rate_income(
    qualified: In<QualifiedDividends>,
    long: In<LongTermGain>,
    overall: In<OverallGain>,
) -> Eval<Money> {
    let (qualified, long, overall) = read_all!(qualified, long, overall)?;
    Ok(qualified + long.min(overall).max(Money::ZERO))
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
    gains: In<CapitalGain>,
    unemployment: In<Unemployment>,
    business: In<BusinessIncome>,
    other: In<OtherIncome>,
) -> Eval<Money> {
    let ((wages, interest, dividends, unemployment), (iras, pensions, gains, business, other)) =
        join(
            read_all!(wages, interest, dividends, unemployment),
            read_all!(iras, pensions, gains, business, other),
        )?;
    Ok(wages + interest + dividends + iras + pensions + gains + unemployment + business + other)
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
// Pay that is taxed like a business, such as a church's, would change the adjustments.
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
    LOWER_RATE_INCOME,
    INCOME_WITHOUT_BENEFITS,
    TOTAL_INCOME,
    AGI,
];
