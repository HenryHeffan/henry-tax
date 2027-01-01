//! The credit for tax that another state charged on pay (Schedule OJC).

use super::numbers::TaxRate;
use super::other_state::{AllIncome, Income, IsTaxed, IsUnusual, Limit, Tax, TaxOnIncome};
use super::{
    BankInterest, IncomeAfterExemptions, LimitedIncomeCredit, NoTaxStatus, OtherJurisdictionCredit,
    TaxedBankInterest, Wages, needs, w2,
};
use crate::engine::{
    Eval, In, List, Money, Param, Return, RoundTo, Rounding, Rule, any_known, read_all, rule,
};
use crate::facts::w2s::states;
use crate::facts::{State, W2s, other_state as answers, w2s};

fn dollars(amount: Money) -> Money {
    amount.round(RoundTo::Dollar, Rounding::HalfUp)
}

fn elsewhere(state: State) -> bool {
    state != State::MA
}

// A W-2 can show a state without an income tax, such as New Hampshire. Nobody whose W-2s only show
// Massachusetts is asked.
#[rule(
    fact = IsTaxed,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 30",
)]
fn is_taxed(
    rows: List<w2s::States, states::State>,
    charged: In<answers::ChargedTax>,
) -> Eval<bool> {
    if !rows.any(states::State, elsewhere)? {
        return Ok(false);
    }
    charged.get()
}

#[rule(
    fact = Income,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 30 worksheet, line 1; Schedule OJC, Amount of income on which you paid taxes",
)]
fn income(taxed: In<IsTaxed>, pay: In<answers::Pay>) -> Eval<Money> {
    if !taxed.get()? {
        return Ok(Money::ZERO);
    }
    pay.get().map(dollars)
}

#[rule(
    fact = Tax,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 30 worksheet, line 8; Schedule OJC, Total tax due before credits",
)]
fn tax(taxed: In<IsTaxed>, tax: In<answers::TaxBeforeCredits>) -> Eval<Money> {
    if !taxed.get()? {
        return Ok(Money::ZERO);
    }
    tax.get().map(dollars)
}

// A worksheet can keep the cents or round each amount (Form 1 Instructions, Whole Dollar Method
// Required). This rounds them.
#[rule(
    fact = TaxOnIncome,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 30 worksheet, lines 4 to 6",
)]
fn tax_on_income(
    rate: Param<TaxRate>,
    income: In<IncomeAfterExemptions>,
    limited: In<LimitedIncomeCredit>,
) -> Eval<Money> {
    let (rate, income, limited) = read_all!(rate, income, limited)?;
    let tax = (income * rate).round(RoundTo::Dollar, Rounding::HalfUp);
    Ok((tax - limited).max(Money::ZERO))
}

#[rule(
    fact = AllIncome,
    scope = Return,
    years = 2023..=2023,
    cite = "2023 Form 1 Instructions, line 30 worksheet, line 2",
)]
fn all_income(
    income: In<super::Income>,
    banks: In<BankInterest>,
    taxed_banks: In<TaxedBankInterest>,
) -> Eval<Money> {
    let (income, banks, taxed_banks) = read_all!(income, banks, taxed_banks)?;
    Ok(income + (banks - taxed_banks))
}

// The exemption for interest from Massachusetts banks ended.
#[rule(
    fact = AllIncome,
    scope = Return,
    years = 2024..,
    cite = "2024 and 2025 Form 1 Instructions, line 30 worksheet, line 2",
)]
fn all_income_v2024(income: In<super::Income>) -> Eval<Money> {
    income.get()
}

// The worksheet doesn't say to round the fraction on line 3.
#[rule(
    fact = Limit,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 30 worksheet, lines 1 to 3 and 7",
)]
fn limit(tax: In<TaxOnIncome>, there: In<Income>, all: In<AllIncome>) -> Eval<Money> {
    let (tax, there, all) = read_all!(tax, there, all)?;
    if all <= Money::ZERO {
        return Ok(Money::ZERO);
    }
    Ok(tax
        .share(there.min(all), all, RoundTo::Dollar, Rounding::HalfUp)
        .unwrap_or(Money::ZERO))
}

#[rule(
    fact = OtherJurisdictionCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 1, line 30; Form 1 Instructions, line 30 worksheet, line 9",
)]
fn other_jurisdiction_credit(
    no_tax: In<NoTaxStatus>,
    limit: In<Limit>,
    tax: In<Tax>,
) -> Eval<Money> {
    let (no_tax, limit, tax) = read_all!(no_tax, limit, tax)?;
    Ok(if no_tax { Money::ZERO } else { limit.min(tax) })
}

#[rule(
    fact = needs::ScheduleOjc,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 30, Note",
)]
fn needs_schedule_ojc(credit: In<OtherJurisdictionCredit>) -> Eval<bool> {
    Ok(credit.get()? != Money::ZERO)
}

// Only tax on income that is also on this return counts, and the instructions don't say how to
// split it.
#[rule(
    fact = w2::MoreTaxedElsewhere,
    scope = W2s,
    years = 2023..,
    cite = "Form 1 Instructions, line 30 worksheet, line 8",
)]
fn more_taxed_elsewhere(
    federal: In<w2s::Wages>,
    state: In<answers::State>,
    rows: List<w2s::States, states::State>,
    wages: List<w2s::States, (states::State, states::Wages)>,
) -> Eval<bool> {
    if !rows.any(states::State, elsewhere)? {
        return Ok(false);
    }
    let state = state.get()?;
    let there = (wages.only(states::State, |row| row == state)).sum(states::Wages)?;
    Ok(there > federal.get()?)
}

#[rule(
    fact = IsUnusual,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 30",
)]
fn is_unusual(
    taxed: In<IsTaxed>,
    unusual: In<answers::IsUnusual>,
    state: In<answers::State>,
    income: In<Income>,
    wages: In<Wages>,
    forms: List<W2s, w2::MoreTaxedElsewhere>,
) -> Eval<bool> {
    if !taxed.get()? {
        return Ok(false);
    }
    any_known([
        unusual.get(),
        state.get().map(|state| !elsewhere(state)),
        read_all!(income, wages).map(|(income, wages)| income > wages),
        forms.any(w2::MoreTaxedElsewhere, |more| more),
    ])
}

pub const RULES: &[Rule] = &[
    IS_TAXED,
    INCOME,
    TAX,
    TAX_ON_INCOME,
    ALL_INCOME,
    ALL_INCOME_V2024,
    LIMIT,
    OTHER_JURISDICTION_CREDIT,
    NEEDS_SCHEDULE_OJC,
    MORE_TAXED_ELSEWHERE,
    IS_UNUSUAL,
];
