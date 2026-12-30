//! Itemized deductions, as on Schedule A.

use super::numbers::{
    GiftsLimitRate, GiftsOfThingsLimit, LowerRateMiddleRate, LowerRateTopRate, MedicalFloorRate,
    MortgageLimit, NetInvestmentIncomeTaxRate, OlderMortgageLimit, StateTaxLimit,
    StateTaxLimitFloor, StateTaxLimitPhaseOutRate, StateTaxLimitPhaseOutStart, TaxRates,
    TaxTableLimit,
};
use super::tax::tax_on;
use super::unhandled::{LargeGifts, LimitedMortgage, OtherDeductions, OtherStatus};
use super::{
    Agi, AlternativeMinimumTax, CharitableGifts, CostOfItemizing, Deduction, GiftsOfMoney,
    GiftsOfThings, ItemizedDeductions, Itemizes, LowerRateIncome, MedicalDeduction,
    MedicalExpenses, MedicalFloor, MortgageInterest, NetInvestmentIncomeTax, PropertyTaxPaid,
    StandardDeduction, StateIncomeTaxPaid, StateTaxDeduction, StateTaxesPaid, TaxableIncome, found,
};
use crate::engine::{
    Date, Eval, ExactAmount, In, List, Money, Param, Return, RoundTo, Rounding, Rule, any_known,
    join, outcomes, read_all, rule,
};
use crate::facts::deductions::{Amount, Kind};
use crate::facts::mortgages::{Interest, Limited, Points, Principal, Started};
use crate::facts::{
    self, Box14Kind, DeductionKind, Deductions, DividendForms, FilingStatus, InterestForms,
    Mortgages, UnemploymentForms, dividend_forms, interest_forms, mortgages, retirement_forms,
    unemployment_forms, w2s,
};

fn dollars(amount: Money) -> Money {
    amount.round(RoundTo::Dollar, Rounding::HalfUp)
}

/// All the deductions of one kind.
fn total(items: List<Deductions, (Kind, Amount)>, wanted: DeductionKind) -> Eval<Money> {
    items.only(Kind, |kind| kind == wanted).sum(Amount)
}

// Income tax is always used, never sales tax. Estimated payments stop the return. What was withheld
// counts even if some comes back later.
#[rule(
    fact = StateIncomeTaxPaid,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Schedule A (Form 1040), line 5a, State and Local Income Taxes",
)]
#[expect(clippy::too_many_arguments, reason = "one for each place it is shown")]
fn state_income_tax_paid(
    states: List<w2s::States, w2s::states::Withheld>,
    localities: List<w2s::Localities, w2s::localities::Withheld>,
    funds: List<w2s::Other, (w2s::other::Kind, w2s::other::Amount)>,
    interest: List<InterestForms, interest_forms::StateWithheld>,
    dividends: List<DividendForms, dividend_forms::StateWithheld>,
    retirement: List<retirement_forms::States, retirement_forms::states::Withheld>,
    retirement_local: List<facts::RetirementForms, retirement_forms::LocalWithheld>,
    unemployment: List<UnemploymentForms, unemployment_forms::StateWithheld>,
    earlier: List<Deductions, (Kind, Amount)>,
) -> Eval<Money> {
    use Box14Kind::{DisabilityInsurance, FamilyLeaveInsurance};
    let fund = |kind| matches!(kind, DisabilityInsurance | FamilyLeaveInsurance);
    let funds = funds.only(w2s::other::Kind, fund);
    let parts = [
        states.sum(w2s::states::Withheld)?,
        localities.sum(w2s::localities::Withheld)?,
        funds.sum(w2s::other::Amount)?,
        interest.sum(interest_forms::StateWithheld)?,
        dividends.sum(dividend_forms::StateWithheld)?,
        retirement.sum(retirement_forms::states::Withheld)?,
        retirement_local.sum(retirement_forms::LocalWithheld)?,
        unemployment.sum(unemployment_forms::StateWithheld)?,
        total(earlier, DeductionKind::StateTaxPaidDirectly)?,
    ];
    Ok(dollars(parts.into_iter().sum()))
}

#[rule(
    fact = PropertyTaxPaid,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Schedule A (Form 1040), line 5b",
)]
fn property_tax_paid(items: List<Deductions, (Kind, Amount)>) -> Eval<Money> {
    total(items, DeductionKind::PropertyTax).map(dollars)
}

#[rule(
    fact = StateTaxesPaid,
    scope = Return,
    years = 2023..,
    cite = "Schedule A (Form 1040), line 5d",
)]
fn state_taxes_paid(
    income_tax: In<StateIncomeTaxPaid>,
    property_tax: In<PropertyTaxPaid>,
) -> Eval<Money> {
    let (income_tax, property_tax) = read_all!(income_tax, property_tax)?;
    Ok(income_tax + property_tax)
}

#[rule(
    fact = StateTaxDeduction,
    scope = Return,
    years = 2023..=2024,
    cite = "Schedule A (Form 1040), line 5e",
)]
fn state_tax_deduction_v2023(
    limit: Param<StateTaxLimit>,
    paid: In<StateTaxesPaid>,
    other_status: In<OtherStatus>,
) -> Eval<Money> {
    let (limit, paid, _) = read_all!(limit, paid, other_status)?;
    Ok(paid.min(limit))
}

#[rule(
    fact = StateTaxDeduction,
    scope = Return,
    years = 2025..,
    cite = "Instructions for Schedule A (Form 1040) (2025), line 5e, \
            State and Local Tax Deduction Worksheet",
)]
fn state_tax_deduction_v2025(
    limit: Param<StateTaxLimit>,
    start: Param<StateTaxLimitPhaseOutStart>,
    rate: Param<StateTaxLimitPhaseOutRate>,
    floor: Param<StateTaxLimitFloor>,
    agi: In<Agi>,
    paid: In<StateTaxesPaid>,
    other_status: In<OtherStatus>,
) -> Eval<Money> {
    let (numbers, facts) = join(
        read_all!(limit, start, rate, floor),
        read_all!(agi, paid, other_status),
    )?;
    let ((limit, start, rate, floor), (agi, paid, _)) = (numbers, facts);
    let over = (agi - start).max(Money::ZERO);
    let less = (over * rate).round(RoundTo::Dollar, Rounding::HalfUp);
    Ok(paid.min((limit - less).max(floor)))
}

#[rule(
    fact = MortgageInterest,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Schedule A (Form 1040), line 8a",
)]
fn mortgage_interest(
    forms: List<Mortgages, Interest>,
    points: List<Mortgages, Points>,
    limited: In<LimitedMortgage>,
) -> Eval<Money> {
    limited.get()?;
    Ok(dollars(forms.sum(Interest)? + points.sum(Points)?))
}

#[rule(
    fact = GiftsOfMoney,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Schedule A (Form 1040), line 11",
)]
fn gifts_of_money(items: List<Deductions, (Kind, Amount)>) -> Eval<Money> {
    total(items, DeductionKind::GiftOfMoney).map(dollars)
}

#[rule(
    fact = GiftsOfThings,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Schedule A (Form 1040), line 12",
)]
fn gifts_of_things(items: List<Deductions, (Kind, Amount)>) -> Eval<Money> {
    total(items, DeductionKind::GiftOfThings).map(dollars)
}

#[rule(
    fact = CharitableGifts,
    scope = Return,
    years = 2023..,
    cite = "Schedule A (Form 1040), line 14",
)]
fn charitable_gifts(
    money: In<GiftsOfMoney>,
    things: In<GiftsOfThings>,
    large: In<LargeGifts>,
) -> Eval<Money> {
    let (money, things, _) = read_all!(money, things, large)?;
    Ok(money + things)
}

#[rule(
    fact = MedicalExpenses,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Schedule A (Form 1040), line 1",
)]
fn medical_expenses(items: List<Deductions, (Kind, Amount)>) -> Eval<Money> {
    total(items, DeductionKind::Medical).map(dollars)
}

#[rule(
    fact = MedicalFloor,
    scope = Return,
    years = 2023..,
    cite = "Schedule A (Form 1040), line 3",
)]
fn medical_floor(rate: Param<MedicalFloorRate>, agi: In<Agi>) -> Eval<Money> {
    let (rate, agi) = read_all!(rate, agi)?;
    Ok((agi * rate).round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = MedicalDeduction,
    scope = Return,
    years = 2023..,
    cite = "Schedule A (Form 1040), line 4",
)]
fn medical_deduction(paid: In<MedicalExpenses>, floor: In<MedicalFloor>) -> Eval<Money> {
    let (paid, floor) = read_all!(paid, floor)?;
    Ok((paid - floor).max(Money::ZERO))
}

#[rule(
    fact = ItemizedDeductions,
    scope = Return,
    years = 2023..,
    cite = "Schedule A (Form 1040), line 17",
)]
fn itemized_deductions(
    medical: In<MedicalDeduction>,
    taxes: In<StateTaxDeduction>,
    interest: In<MortgageInterest>,
    gifts: In<CharitableGifts>,
    other: In<OtherDeductions>,
) -> Eval<Money> {
    let (medical, taxes, interest, gifts, _) = read_all!(medical, taxes, interest, gifts, other)?;
    Ok(medical + taxes + interest + gifts)
}

// When the itemized ones are larger, they never give more tax. When they are a little smaller, they
// can still give less, which `itemizing_might_help` looks for.
#[rule(
    fact = Itemizes,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 12 (line 12e in 2025), Itemized Deductions",
)]
fn itemizes(itemized: In<ItemizedDeductions>, standard: In<StandardDeduction>) -> Eval<bool> {
    let (itemized, standard) = read_all!(itemized, standard)?;
    Ok(itemized > standard)
}

#[rule(
    fact = Deduction,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, line 12 (line 12e in 2025)",
)]
fn deduction(
    itemizes: In<Itemizes>,
    itemized: In<ItemizedDeductions>,
    standard: In<StandardDeduction>,
) -> Eval<Money> {
    let (itemizes, itemized, standard) = read_all!(itemizes, itemized, standard)?;
    Ok(if itemizes { itemized } else { standard })
}

// A state can give more to someone who itemizes, even when that is the smaller deduction. Income at
// ordinary rates pushes up the income at lower rates, so this can be less than the real cost.
#[rule(
    fact = CostOfItemizing,
    scope = Return,
    years = 2023..,
    cite = "Schedule A (Form 1040), line 18; Instructions for Form 1040, line 16",
)]
fn cost_of_itemizing(
    rates: Param<TaxRates>,
    table_limit: Param<TaxTableLimit>,
    itemized: In<ItemizedDeductions>,
    standard: In<StandardDeduction>,
    taxable: In<TaxableIncome>,
    lower_rate: In<LowerRateIncome>,
    status: In<FilingStatus>,
) -> Eval<Money> {
    let (rates, table_limit) = read_all!(rates, table_limit)?;
    let (itemized, standard, taxable, lower_rate, status) =
        read_all!(itemized, standard, taxable, lower_rate, status)?;
    let ordinary = taxable - lower_rate;
    // Some of the standard deduction may do nothing here, so losing it may cost nothing.
    if itemized >= standard || ordinary <= Money::ZERO {
        return Ok(Money::ZERO);
    }
    let tax = |income| tax_on(income, rates(status), table_limit);
    Ok(tax(ordinary + (standard - itemized)) - tax(ordinary))
}

// Publication 936 is needed when any of these is true. New York's own limits are never lower.
#[rule(
    fact = found::LimitedMortgage,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Schedule A (Form 1040), line 8, Limits on home mortgage interest; \
            Form 1098, Instructions for Payer/Borrower, boxes 2 to 4",
)]
fn limited_mortgage(
    limit: Param<MortgageLimit>,
    older_limit: Param<OlderMortgageLimit>,
    limited: List<Mortgages, Limited>,
    refunds: List<Mortgages, mortgages::Refund>,
    unknown: List<Mortgages, (Interest, Principal)>,
    owed: List<Mortgages, Principal>,
    started: List<Mortgages, Started>,
) -> Eval<bool> {
    let (limit, older_limit) = read_all!(limit, older_limit)?;
    let filled = |amount| amount != Money::ZERO;
    let too_large = owed.sum(Principal).and_then(|owed| {
        if owed <= limit {
            return Ok(false);
        }
        let older = |date: Date| (date.year(), date.month(), date.day()) <= (2017, 12, 15);
        Ok(owed > older_limit || !started.all(Started, older)?)
    });
    any_known([
        limited.any(Limited, |yes| yes),
        refunds.any(mortgages::Refund, filled),
        unknown
            .only(Interest, filled)
            .any(Principal, |owed| !filled(owed)),
        too_large,
    ])
}

// The minimum tax allows gifts and interest, but not the standard deduction. The tax on investment
// income allows some of the state tax. Both can make up for a smaller deduction. The most that the
// second can save is its rate on all of the state tax. Giving up the difference costs at least the
// middle rate for dividends, because income over that tax's threshold is never taxed at less. With
// minimum tax, it can cost only the step from there to the top rate for dividends.
#[rule(
    fact = found::ItemizingMightHelp,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 6251, Who Must File; Instructions for Form 8960, line 9b",
)]
#[expect(clippy::too_many_arguments, reason = "both deductions and both taxes")]
fn itemizing_might_help(
    investment_rate: Param<NetInvestmentIncomeTaxRate>,
    middle_rate: Param<LowerRateMiddleRate>,
    top_rate: Param<LowerRateTopRate>,
    itemizes: In<Itemizes>,
    itemized: In<ItemizedDeductions>,
    standard: In<StandardDeduction>,
    state_tax: In<StateTaxDeduction>,
    minimum_tax: In<AlternativeMinimumTax>,
    investment_tax: In<NetInvestmentIncomeTax>,
) -> Eval<bool> {
    let (rates, deductions, taxes) = {
        let rates = read_all!(investment_rate, middle_rate, top_rate);
        let deductions = read_all!(itemizes, itemized, standard, state_tax);
        let taxes = read_all!(minimum_tax, investment_tax);
        let ((rates, deductions), taxes) = join(join(rates, deductions), taxes)?;
        (rates, deductions, taxes)
    };
    let (investment_rate, middle_rate, top_rate) = rates;
    let (itemizes, itemized, standard, state_tax) = deductions;
    let (minimum_tax, investment_tax) = taxes;
    if itemizes {
        return Ok(false);
    }
    let cents = |amount: ExactAmount| amount.round(RoundTo::Cent, Rounding::HalfUp);
    let saves = cents(state_tax * investment_rate);
    let least_rate = if minimum_tax > Money::ZERO {
        top_rate - middle_rate
    } else {
        middle_rate
    };
    let costs = cents((standard - itemized) * least_rate);
    Ok(minimum_tax > Money::ZERO && itemized > state_tax
        || investment_tax > Money::ZERO && saves > costs)
}

// Publication 526 or Form 8283 is needed when either is true.
#[rule(
    fact = found::LargeGifts,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Schedule A (Form 1040), Limit on the amount you can deduct, \
            and line 12, Deduction more than $500",
)]
fn large_gifts(
    rate: Param<GiftsLimitRate>,
    things_limit: Param<GiftsOfThingsLimit>,
    money: List<Deductions, (Kind, Amount)>,
    things: List<Deductions, (Kind, Amount)>,
    agi: In<Agi>,
) -> Eval<bool> {
    let (rate, things_limit) = read_all!(rate, things_limit)?;
    let money = total(money, DeductionKind::GiftOfMoney)?;
    let things = total(things, DeductionKind::GiftOfThings)?;
    if money + things == Money::ZERO {
        return Ok(false);
    }
    if things > things_limit {
        return Ok(true);
    }
    let most = (agi.get()? * rate).round(RoundTo::Dollar, Rounding::HalfUp);
    Ok(dollars(money) + dollars(things) > most)
}

#[rule(
    fact = found::OtherDeductions,
    scope = Return,
    years = 2023..,
    cite = "Schedule A (Form 1040), lines 5a to 16",
)]
fn other_deductions(items: List<Deductions, Kind>) -> Eval<bool> {
    items.any(Kind, |kind| kind == DeductionKind::SomethingElse)
}

outcomes! {
    DeductionKind {
        PropertyTax => PROPERTY_TAX_PAID,
        GiftOfMoney => GIFTS_OF_MONEY,
        GiftOfThings => GIFTS_OF_THINGS,
        Medical => MEDICAL_EXPENSES,
        StateTaxPaidDirectly => STATE_INCOME_TAX_PAID,
        UnionDues => "Only New York lets people deduct them.",
        SomethingElse => OTHER_DEDUCTIONS,
    }
}

pub const RULES: &[Rule] = &[
    STATE_INCOME_TAX_PAID,
    PROPERTY_TAX_PAID,
    STATE_TAXES_PAID,
    STATE_TAX_DEDUCTION_V2023,
    STATE_TAX_DEDUCTION_V2025,
    MORTGAGE_INTEREST,
    GIFTS_OF_MONEY,
    GIFTS_OF_THINGS,
    CHARITABLE_GIFTS,
    MEDICAL_EXPENSES,
    MEDICAL_FLOOR,
    MEDICAL_DEDUCTION,
    ITEMIZED_DEDUCTIONS,
    ITEMIZES,
    DEDUCTION,
    COST_OF_ITEMIZING,
    LIMITED_MORTGAGE,
    LARGE_GIFTS,
    ITEMIZING_MIGHT_HELP,
    OTHER_DEDUCTIONS,
];

#[cfg(test)]
mod tests;
