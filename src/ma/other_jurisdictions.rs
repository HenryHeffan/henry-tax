//! The credit for tax that another state charged on pay (Schedule OJC).

use super::numbers::TaxRate;
use super::other_state::{Credit, Income, Limit, Tax};
use super::other_states::{AllIncome, IsTaxed, IsUnusual, LimitsDiffer, Overlap, TaxOnIncome};
use super::{
    BankInterest, IncomeAfterExemptions, LimitedIncomeCredit, NoTaxStatus, OtherJurisdictionCredit,
    TaxedBankInterest, Wages, needs, unhandled, w2,
};
use crate::engine::{
    Eval, In, List, Money, Param, Return, RoundTo, Rounding, Rule, any_known, join, read_all, rule,
};
use crate::facts::w2s::states;
use crate::facts::{HadOtherStateTax, OtherStates, State, W2s, other_states as answers, w2s};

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
fn is_taxed(rows: List<w2s::States, states::State>, charged: In<HadOtherStateTax>) -> Eval<bool> {
    if !rows.any(states::State, elsewhere)? {
        return Ok(false);
    }
    charged.get()
}

#[rule(
    fact = Income,
    scope = OtherStates,
    years = 2023..,
    cite = "Form 1 Instructions, line 30 worksheet, line 1; Schedule OJC, Amount of income on which you paid taxes",
)]
fn income(pay: In<answers::Pay>) -> Eval<Money> {
    pay.get().map(dollars)
}

#[rule(
    fact = Tax,
    scope = OtherStates,
    years = 2023..,
    cite = "Form 1 Instructions, line 30 worksheet, line 8; Schedule OJC, Total tax due before credits",
)]
fn tax(tax: In<answers::TaxBeforeCredits>) -> Eval<Money> {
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
    scope = OtherStates,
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

// Each state has its own limit here. `LimitsDiffer` stops when one limit for all of them would give
// another credit.
#[rule(
    fact = Credit,
    scope = OtherStates,
    years = 2023..,
    cite = "Form 1 Instructions, line 30 worksheet, line 9; M.G.L. c. 62, section 6(a)",
)]
fn credit(limit: In<Limit>, tax: In<Tax>) -> Eval<Money> {
    let (limit, tax) = read_all!(limit, tax)?;
    Ok(limit.min(tax))
}

#[rule(
    fact = OtherJurisdictionCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 1, lines 27 and 30",
)]
fn other_jurisdiction_credit(
    taxed: In<IsTaxed>,
    no_tax: In<NoTaxStatus>,
    credits: List<OtherStates, Credit>,
    unhandled: In<unhandled::OtherState>,
) -> Eval<Money> {
    if !taxed.get()? || no_tax.get()? {
        return Ok(Money::ZERO);
    }
    // Both are read, so that everything still missing is asked at once.
    join(credits.sum(Credit), unhandled.get()).map(|(credit, _)| credit)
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

// Tax on pay that Massachusetts doesn't tax can't count, and the instructions don't say how to split it.
// A state can tax money that goes into a 403(b) plan, for example. Another question asks about that,
// but not everyone knows. Two states can each have a row with all of the pay.
#[rule(
    fact = w2::MoreTaxedElsewhere,
    scope = W2s,
    years = 2023..,
    cite = "Form 1 Instructions, line 30 worksheet, line 8",
)]
fn more_taxed_elsewhere(
    federal: In<w2s::Wages>,
    rows: List<w2s::States, states::State>,
    wages: List<w2s::States, (states::State, states::Wages)>,
) -> Eval<bool> {
    if !rows.any(states::State, elsewhere)? {
        return Ok(false);
    }
    let by_state = wages
        .only(states::State, elsewhere)
        .by(states::State)
        .sum(states::Wages);
    let (federal, by_state) = join(federal.get(), by_state)?;
    Ok(by_state.into_values().any(|there| there > federal))
}

// Box 17 shows which states took tax, so a state without an income tax can have a row with all of the
// pay. Not every state that charges tax takes it from pay, so another question asks about this too.
#[rule(
    fact = w2::TaxedTwice,
    scope = W2s,
    years = 2023..,
    cite = "Form 1 Instructions, line 30 worksheet, line 8",
)]
fn taxed_twice(
    federal: In<w2s::Wages>,
    rows: List<w2s::States, states::State>,
    taxed: List<w2s::States, (states::State, states::Withheld, states::Wages)>,
) -> Eval<bool> {
    if !rows.any(states::State, elsewhere)? {
        return Ok(false);
    }
    let taxed = taxed
        .only(states::State, elsewhere)
        .only(states::Withheld, |withheld| withheld != Money::ZERO)
        .sum(states::Wages);
    let (federal, taxed) = join(federal.get(), taxed)?;
    Ok(taxed > federal)
}

#[rule(
    fact = IsUnusual,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 30",
)]
fn is_unusual(
    taxed: In<IsTaxed>,
    unusual: List<OtherStates, answers::IsUnusual>,
    states: List<OtherStates, answers::State>,
    listed: List<OtherStates, answers::State>,
    overlap: In<Overlap>,
    limits_differ: In<LimitsDiffer>,
    forms: List<W2s, w2::MoreTaxedElsewhere>,
) -> Eval<bool> {
    if !taxed.get()? {
        return Ok(false);
    }
    any_known([
        unusual.any(answers::IsUnusual, |yes| yes),
        states.any(answers::State, |state| !elsewhere(state)),
        // They said that another state charged tax, so an empty list is a mistake.
        listed.count().map(|count| count == 0),
        overlap.get(),
        limits_differ.get(),
        forms.any(w2::MoreTaxedElsewhere, |more| more),
    ])
}

// Two states can tax the same pay, such as the one where the work was done and the one where the
// employer is. The instructions don't say how to split the home state's tax on it.
#[rule(
    fact = Overlap,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 30",
)]
fn overlap(
    states: List<OtherStates, answers::State>,
    listed: List<OtherStates, (answers::State, answers::Pay)>,
    wages: In<Wages>,
    forms: List<W2s, w2::TaxedTwice>,
) -> Eval<bool> {
    let by_state = listed.by(answers::State).sum(answers::Pay);
    let pay = (by_state.clone()).map(|by_state| by_state.into_values().sum::<Money>());
    any_known([
        join(states.count(), by_state).map(|(count, by_state)| by_state.len() < count),
        // Cents are added first, as they are for all wages.
        join(pay, wages.get()).map(|(pay, wages)| dollars(pay) > wages),
        forms.any(w2::TaxedTwice, |twice| twice),
    ])
}

// The law limits the tax on each item of income, and the schedule has a row for each state. But the
// introduction to line 30 compares the tax of all jurisdictions with the tax on all of the income that
// they taxed. That only gives another credit if one state's tax is over its limit and another's is
// under, apart from $1 or so that rounding one limit instead of several can make.
#[rule(
    fact = LimitsDiffer,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 30; M.G.L. c. 62, section 6(a)",
)]
fn limits_differ(
    taxes: List<OtherStates, Tax>,
    limits: List<OtherStates, Limit>,
    credits: List<OtherStates, Credit>,
) -> Eval<bool> {
    let (taxes, limits) = join(taxes.sum(Tax), limits.sum(Limit))?;
    Ok(credits.sum(Credit)? != taxes.min(limits))
}

pub const RULES: &[Rule] = &[
    IS_TAXED,
    INCOME,
    TAX,
    TAX_ON_INCOME,
    ALL_INCOME,
    ALL_INCOME_V2024,
    LIMIT,
    CREDIT,
    OTHER_JURISDICTION_CREDIT,
    NEEDS_SCHEDULE_OJC,
    MORE_TAXED_ELSEWHERE,
    TAXED_TWICE,
    IS_UNUSUAL,
    OVERLAP,
    LIMITS_DIFFER,
];
