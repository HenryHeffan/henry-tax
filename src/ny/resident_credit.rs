//! The credit for tax that another state charged on pay (Form IT-112-R).

use super::other_state::{
    Adjustments, AlreadyPaid, BalanceDue, Changes, Income, IsTaxed, IsUnusual, Limit, Overpaid,
    Pay, Share, Tax, TaxBeforeCredit, UpToLimit,
};
use super::{Agi, HouseholdCredit, IncomeTax, ResidentCredit, needs, w2};
use crate::engine::{
    Eval, In, List, Money, Rate, Return, RoundTo, Rounding, Rule, any_known, read_all, rule,
};
use crate::facts::w2s::states;
use crate::facts::{State, W2s, other_state as answers, w2s};
use crate::us;

fn dollars(amount: Money) -> Money {
    amount.round(RoundTo::Dollar, Rounding::HalfUp)
}

fn elsewhere(state: State) -> bool {
    state != State::NY
}

// A W-2 can show a state that has no income tax, or whose tax comes to nothing. Nobody whose W-2s
// only show New York is asked.
#[rule(
    fact = IsTaxed,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 41",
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

/// An answer about the other state, which only matters to someone whom it charged tax.
fn answer(taxed: In<IsTaxed>, amount: impl FnOnce() -> Eval<Money>) -> Eval<Money> {
    if taxed.get()? {
        amount().map(dollars)
    } else {
        Ok(Money::ZERO)
    }
}

#[rule(
    fact = Pay,
    scope = Return,
    years = 2023..,
    cite = "Form IT-112-R, line 1, column B",
)]
fn pay(taxed: In<IsTaxed>, pay: In<answers::Pay>) -> Eval<Money> {
    answer(taxed, || pay.get())
}

// Nobody without adjustments on the federal return is asked.
#[rule(
    fact = Adjustments,
    scope = Return,
    years = 2023..,
    cite = "Form IT-112-R, line 17, column B, and the instructions for column B",
)]
fn adjustments(
    taxed: In<IsTaxed>,
    federal: In<us::TotalAdjustments>,
    allowed: In<answers::Adjustments>,
) -> Eval<Money> {
    answer(taxed, || {
        if federal.get()? == Money::ZERO {
            return Ok(Money::ZERO);
        }
        allowed.get()
    })
}

#[rule(
    fact = Income,
    scope = Return,
    years = 2023..,
    cite = "Form IT-112-R, lines 18 to 22, column B",
)]
fn income(pay: In<Pay>, adjustments: In<Adjustments>) -> Eval<Money> {
    let (pay, adjustments) = read_all!(pay, adjustments)?;
    Ok(pay - adjustments)
}

#[rule(
    fact = Changes,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-112-R, line 19",
)]
fn changes(federal: In<us::Agi>, agi: In<Agi>) -> Eval<Money> {
    let (federal, agi) = read_all!(federal, agi)?;
    Ok(agi - federal)
}

#[rule(
    fact = Tax,
    scope = Return,
    years = 2023..,
    cite = "Form IT-112-R, line 24",
)]
fn tax(taxed: In<IsTaxed>, tax: In<answers::Tax>) -> Eval<Money> {
    answer(taxed, || tax.get())
}

#[rule(
    fact = AlreadyPaid,
    scope = Return,
    years = 2023..,
    cite = "Form IT-112-R, line 35",
)]
fn already_paid(taxed: In<IsTaxed>, paid: In<answers::AlreadyPaid>) -> Eval<Money> {
    answer(taxed, || paid.get())
}

// Lines 25 and 33 only differ with a separate tax on a lump sum, or credits that we don't handle.
#[rule(
    fact = TaxBeforeCredit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-112-R, line 25 worksheet and lines 31 to 33",
)]
fn tax_before_credit(tax: In<IncomeTax>, household: In<HouseholdCredit>) -> Eval<Money> {
    let (tax, household) = read_all!(tax, household)?;
    Ok((tax - household).max(Money::ZERO))
}

// It can be more than 1. Without any income there is no tax to take the credit off.
#[rule(
    fact = Share,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-112-R, line 26",
)]
fn share(there: In<Income>, all: In<Agi>) -> Eval<Rate> {
    let (there, all) = read_all!(there, all)?;
    if there <= Money::ZERO || all <= Money::ZERO {
        return Ok(Rate::ZERO);
    }
    Ok(Rate::ratio(there, all, 4, Rounding::HalfUp).unwrap_or(Rate::ZERO))
}

#[rule(
    fact = Limit,
    scope = Return,
    years = 2023..,
    cite = "Form IT-112-R, line 27",
)]
fn limit(tax: In<TaxBeforeCredit>, share: In<Share>) -> Eval<Money> {
    let (tax, share) = read_all!(tax, share)?;
    Ok((tax * share).round(RoundTo::Dollar, Rounding::HalfUp))
}

// The instructions for line 28, and Tax Law section 620(c)(2), also say that the credit can't leave
// less tax than there would be without the income from the other state. The form has no line for
// that. Line 27 is nearly always the lower limit, because the share of income that goes to tax rises
// with income. The steps of the tax table can make it a few dollars too high.
#[rule(
    fact = UpToLimit,
    scope = Return,
    years = 2023..,
    cite = "Form IT-112-R, lines 28 to 30",
)]
fn up_to_limit(tax: In<Tax>, limit: In<Limit>) -> Eval<Money> {
    let (tax, limit) = read_all!(tax, limit)?;
    Ok(tax.min(limit))
}

#[rule(
    fact = ResidentCredit,
    scope = Return,
    years = 2023..,
    cite = "Form IT-112-R, line 34; Form IT-201, line 41",
)]
fn resident_credit(credit: In<UpToLimit>, tax: In<TaxBeforeCredit>) -> Eval<Money> {
    let (credit, tax) = read_all!(credit, tax)?;
    Ok(credit.min(tax))
}

#[rule(
    fact = Overpaid,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-112-R, line 36",
)]
fn overpaid(tax: In<Tax>, paid: In<AlreadyPaid>) -> Eval<Money> {
    let (tax, paid) = read_all!(tax, paid)?;
    Ok((paid - tax).max(Money::ZERO))
}

#[rule(
    fact = BalanceDue,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-112-R, line 37",
)]
fn balance_due(tax: In<Tax>, paid: In<AlreadyPaid>) -> Eval<Money> {
    let (tax, paid) = read_all!(tax, paid)?;
    Ok((tax - paid).max(Money::ZERO))
}

#[rule(
    fact = needs::It112r,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 41",
)]
fn needs_it112r(credit: In<ResidentCredit>) -> Eval<bool> {
    Ok(credit.get()? != Money::ZERO)
}

// Tax on pay that New York doesn't tax can't count, and the instructions don't say how to split it.
// A state can tax money that goes into a 403(b) plan, for example. Another question asks about that,
// but not everyone knows.
#[rule(
    fact = w2::MoreTaxedElsewhere,
    scope = W2s,
    years = 2023..,
    cite = "Instructions for Form IT-112-R, lines 1 through 18 and line 24",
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
    cite = "Instructions for Form IT-112-R, general instructions, and lines 1 through 24",
)]
fn is_unusual(
    taxed: In<IsTaxed>,
    unusual: In<answers::IsUnusual>,
    state: In<answers::State>,
    pay: In<Pay>,
    wages: In<us::Wages>,
    forms: List<W2s, w2::MoreTaxedElsewhere>,
) -> Eval<bool> {
    if !taxed.get()? {
        return Ok(false);
    }
    any_known([
        unusual.get(),
        state.get().map(|state| !elsewhere(state)),
        read_all!(pay, wages).map(|(pay, wages)| pay > wages),
        forms.any(w2::MoreTaxedElsewhere, |more| more),
    ])
}

pub const RULES: &[Rule] = &[
    IS_TAXED,
    PAY,
    ADJUSTMENTS,
    INCOME,
    CHANGES,
    TAX,
    ALREADY_PAID,
    TAX_BEFORE_CREDIT,
    SHARE,
    LIMIT,
    UP_TO_LIMIT,
    RESIDENT_CREDIT,
    OVERPAID,
    BALANCE_DUE,
    NEEDS_IT112R,
    MORE_TAXED_ELSEWHERE,
    IS_UNUSUAL,
];
