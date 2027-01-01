//! The credit for tax that other states charged on pay (Form IT-112-R, one for each of them).

use super::other_state::{
    Adjustments, AlreadyPaid, BalanceDue, FromTheRest, Income, Limit, Overpaid, Pay, Share, Tax,
    UpToLimit,
};
use super::other_states::{Changes, IsTaxed, IsUnusual, Overlap, TaxBeforeCredit, Total};
use super::{Agi, HouseholdCredit, IncomeTax, ResidentCredit, needs, unhandled, w2};
use crate::engine::{
    Eval, In, List, Money, Rate, Return, RoundTo, Rounding, Rule, any_known, join, read_all, rule,
};
use crate::facts::w2s::states;
use crate::facts::{HadOtherStateTax, OtherStates, State, W2s, other_states as answers, w2s};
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
fn is_taxed(rows: List<w2s::States, states::State>, charged: In<HadOtherStateTax>) -> Eval<bool> {
    if !rows.any(states::State, elsewhere)? {
        return Ok(false);
    }
    charged.get()
}

#[rule(
    fact = Pay,
    scope = OtherStates,
    years = 2023..,
    cite = "Form IT-112-R, line 1, column B",
)]
fn pay(pay: In<answers::Pay>) -> Eval<Money> {
    pay.get().map(dollars)
}

// Nobody without adjustments on the federal return is asked.
#[rule(
    fact = Adjustments,
    scope = OtherStates,
    years = 2023..,
    cite = "Form IT-112-R, line 17, column B, and the instructions for column B",
)]
fn adjustments(
    federal: In<us::TotalAdjustments>,
    allowed: In<answers::Adjustments>,
) -> Eval<Money> {
    if federal.get()? == Money::ZERO {
        return Ok(Money::ZERO);
    }
    allowed.get().map(dollars)
}

#[rule(
    fact = Income,
    scope = OtherStates,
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
    scope = OtherStates,
    years = 2023..,
    cite = "Form IT-112-R, line 24",
)]
fn tax(tax: In<answers::Tax>) -> Eval<Money> {
    tax.get().map(dollars)
}

#[rule(
    fact = AlreadyPaid,
    scope = OtherStates,
    years = 2023..,
    cite = "Form IT-112-R, line 35",
)]
fn already_paid(paid: In<answers::AlreadyPaid>) -> Eval<Money> {
    paid.get().map(dollars)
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
    scope = OtherStates,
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
    scope = OtherStates,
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
    scope = OtherStates,
    years = 2023..,
    cite = "Form IT-112-R, line 28",
)]
fn up_to_limit(tax: In<Tax>, limit: In<Limit>) -> Eval<Money> {
    let (tax, limit) = read_all!(tax, limit)?;
    Ok(tax.min(limit))
}

#[rule(
    fact = Total,
    scope = Return,
    years = 2023..,
    cite = "Form IT-112-R, line 30; Instructions for Form IT-112-R, line 29",
)]
fn total(taxed: In<IsTaxed>, credits: List<OtherStates, UpToLimit>) -> Eval<Money> {
    if !taxed.get()? {
        return Ok(Money::ZERO);
    }
    credits.sum(UpToLimit)
}

#[rule(
    fact = FromTheRest,
    scope = OtherStates,
    years = 2023..,
    cite = "Instructions for Form IT-112-R, line 29",
)]
fn from_the_rest(total: In<Total>, this: In<UpToLimit>) -> Eval<Money> {
    let (total, this) = read_all!(total, this)?;
    Ok(total - this)
}

#[rule(
    fact = ResidentCredit,
    scope = Return,
    years = 2023..,
    cite = "Form IT-112-R, line 34; Form IT-201, line 41",
)]
fn resident_credit(
    taxed: In<IsTaxed>,
    credit: In<Total>,
    tax: In<TaxBeforeCredit>,
    unhandled: In<unhandled::OtherState>,
) -> Eval<Money> {
    if !taxed.get()? {
        return Ok(Money::ZERO);
    }
    let (credit, tax, _) = read_all!(credit, tax, unhandled)?;
    Ok(credit.min(tax))
}

#[rule(
    fact = Overpaid,
    scope = OtherStates,
    years = 2023..,
    cite = "Instructions for Form IT-112-R, line 36",
)]
fn overpaid(tax: In<Tax>, paid: In<AlreadyPaid>) -> Eval<Money> {
    let (tax, paid) = read_all!(tax, paid)?;
    Ok((paid - tax).max(Money::ZERO))
}

#[rule(
    fact = BalanceDue,
    scope = OtherStates,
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
// but not everyone knows. Two states can each have a row with all of the pay.
#[rule(
    fact = w2::MoreTaxedElsewhere,
    scope = W2s,
    years = 2023..,
    cite = "Instructions for Form IT-112-R, lines 1 through 18 and line 24",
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
    cite = "Instructions for Form IT-112-R, lines 1 through 18 and line 24",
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
    cite = "Instructions for Form IT-112-R, general instructions, and lines 1 through 24",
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
    cite = "Instructions for Form IT-112-R, lines 1 through 24",
)]
fn overlap(
    states: List<OtherStates, answers::State>,
    listed: List<OtherStates, (answers::State, answers::Pay)>,
    wages: In<us::Wages>,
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
    TOTAL,
    FROM_THE_REST,
    RESIDENT_CREDIT,
    OVERPAID,
    BALANCE_DUE,
    NEEDS_IT112R,
    MORE_TAXED_ELSEWHERE,
    TAXED_TWICE,
    IS_UNUSUAL,
    OVERLAP,
];
