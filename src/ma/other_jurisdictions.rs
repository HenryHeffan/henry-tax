//! The credit for tax that another state charged on pay (Schedule OJC).

use super::numbers::TaxRate;
use super::other_state::{Income, Tax};
use super::other_states::{
    AllIncome, Income as AllTaxed, IsTaxed, IsUnusual, Limit, Overlap, Tax as AllTax, TaxOnIncome,
};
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

// The Department of Revenue lets someone compare the tax of all the states with one limit for all of
// them, which gives at least as much as a limit for each, before rounding.
#[rule(
    fact = AllTaxed,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 30 worksheet, line 1; Directive 93-2",
)]
fn all_taxed(each: List<OtherStates, Income>) -> Eval<Money> {
    each.sum(Income)
}

#[rule(
    fact = AllTax,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 30 worksheet, line 8; Directive 93-2",
)]
fn all_tax(each: List<OtherStates, Tax>) -> Eval<Money> {
    each.sum(Tax)
}

// The worksheet doesn't say to round the fraction on line 3.
#[rule(
    fact = Limit,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 30 worksheet, lines 1 to 3 and 7; Directive 93-2",
)]
fn limit(tax: In<TaxOnIncome>, there: In<AllTaxed>, all: In<AllIncome>) -> Eval<Money> {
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
    cite = "Form 1, lines 27 and 30; Form 1 Instructions, line 30 worksheet, line 9; M.G.L. c. 62, \
            section 6(a); Directive 93-2",
)]
fn other_jurisdiction_credit(
    taxed: In<IsTaxed>,
    no_tax: In<NoTaxStatus>,
    limit: In<Limit>,
    tax: In<AllTax>,
    unhandled: In<unhandled::OtherState>,
) -> Eval<Money> {
    if !taxed.get()? || no_tax.get()? {
        return Ok(Money::ZERO);
    }
    // Both are read, so that everything still missing is asked at once.
    join(join(limit.get(), tax.get()), unhandled.get()).map(|((limit, tax), _)| limit.min(tax))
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

pub const RULES: &[Rule] = &[
    IS_TAXED,
    INCOME,
    TAX,
    TAX_ON_INCOME,
    ALL_INCOME,
    ALL_INCOME_V2024,
    ALL_TAXED,
    ALL_TAX,
    LIMIT,
    OTHER_JURISDICTION_CREDIT,
    NEEDS_SCHEDULE_OJC,
    MORE_TAXED_ELSEWHERE,
    TAXED_TWICE,
    IS_UNUSUAL,
    OVERLAP,
];
