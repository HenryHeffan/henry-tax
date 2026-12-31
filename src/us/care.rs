//! The credit for what someone paid for childcare so that they could work.

use std::num::NonZeroU32;

use super::numbers::{
    CareBenefitsLimit, CareCostsMost, CareCostsMostForOne, CareCreditHighestPercent,
    CareCreditIncomeStep, CareCreditLowestPercent, CareCreditPercentFallsFrom,
    FirstBirthYearTurning13,
};
use super::{
    Agi, CareBenefits, CareCosts, CareCostsIncurred, CareCostsLimit, CareCostsThatCount,
    CareCredit, CareCreditBeforeLimit, CareCreditPercent, CareLimitAfterBenefits, ChildrenInCare,
    ForeignTaxCredit, LimitedCareCosts, TaxBeforeCredits, TaxForCareCredit, care_provider,
    dependent, found, person, unhandled,
};
use crate::engine::{
    Date, Dependent, Eval, In, List, Money, Param, Person, Rate, Return, RoundTo, Rounding, Rule,
    any_known, join, read_all, rule,
};
use crate::facts::dependent as child;
use crate::facts::{
    self, CareProviders, FilingStatus, HasDependents, HasUnusualCare, HasUnusualCareBenefits,
    PaidForCare, W2s, care_providers, w2s,
};

const DOLLAR: RoundTo = RoundTo::Dollars(NonZeroU32::MIN);

// A child counts for the part of the year before their 13th birthday. One born on January 1 turned 13
// before it began.
#[rule(
    fact = dependent::CanBeInCare,
    scope = Dependent,
    years = 2023..,
    cite = "Instructions for Form 2441, Qualifying Person(s), item 1",
)]
fn can_be_in_care(
    turning_13: Param<FirstBirthYearTurning13>,
    supported: In<dependent::Supported>,
    born: In<child::BirthDate>,
) -> Eval<bool> {
    let turning_13 = turning_13.get()?;
    let born: Date = born.get()?;
    let after = (u32::from(born.year()), born.month(), born.day()) > (turning_13, 1, 1);
    Ok(after && supported.get()?)
}

#[rule(
    fact = dependent::CareCosts,
    scope = Dependent,
    years = 2023..,
    cite = "Form 2441, line 2, column (d)",
)]
fn costs_for_one(
    paid: In<PaidForCare>,
    can: In<dependent::CanBeInCare>,
    costs: In<child::CareCosts>,
) -> Eval<Money> {
    if !paid.get()? || !can.get()? {
        return Ok(Money::ZERO);
    }
    costs.get()
}

#[rule(
    fact = dependent::CareCostsShown,
    scope = Dependent,
    years = 2023..,
    cite = "Form 2441, line 2, column (d)",
)]
fn costs_shown(costs: In<dependent::CareCosts>) -> Eval<Money> {
    Ok(costs.get()?.round(DOLLAR, Rounding::HalfUp))
}

#[rule(
    fact = care_provider::AmountShown,
    scope = CareProviders,
    years = 2023..,
    cite = "Form 2441, line 1, column (e) (column (d) in some years)",
)]
fn amount_shown(amount: In<care_providers::Amount>) -> Eval<Money> {
    Ok(amount.get()?.round(DOLLAR, Rounding::HalfUp))
}

#[rule(
    fact = found::UnusualCare,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 2441, Qualifying Person(s), items 2 and 3; line 1, column (d); \
            If You or Your Spouse Was a Student or Disabled; line 9b",
)]
fn unusual_care(
    any: In<HasDependents>,
    paid: In<PaidForCare>,
    unusual: In<HasUnusualCare>,
    providers: List<CareProviders, care_providers::Employee>,
) -> Eval<bool> {
    if !any.get()? || !paid.get()? {
        return Ok(false);
    }
    any_known([
        unusual.get(),
        providers.any(care_providers::Employee, |yes| yes),
    ])
}

// Everyone who was paid must be on the form, with what an employer's plan paid them. So the children's
// costs and the benefits can't be more than they got. Benefits over the full cost, or costs that
// include the benefits, stop the return for a better reason.
#[rule(
    fact = found::UnmatchedCare,
    scope = Return,
    years = 2023..,
    cite = "Form 2441, Part I; Instructions for Form 2441, line 1, column (e), and line 2, column (d)",
)]
fn unmatched_care(
    any: In<HasDependents>,
    paid: In<PaidForCare>,
    children: List<Dependent, dependent::CareCosts>,
    providers: List<CareProviders, care_providers::Amount>,
    forms: List<W2s, w2s::DependentCareBenefits>,
    incurred: In<facts::CareCostsIncurred>,
) -> Eval<bool> {
    if !any.get()? || !paid.get()? {
        return Ok(false);
    }
    let costs = children.sum(dependent::CareCosts);
    let benefits = forms.sum(w2s::DependentCareBenefits);
    let ((costs, amounts), benefits) =
        join(join(costs, providers.sum(care_providers::Amount)), benefits)?;
    if benefits == Money::ZERO {
        return Ok(costs > amounts);
    }
    Ok((costs + benefits).min(incurred.get()?) > amounts)
}

// Two children raise the limit even if only one of them cost anything.
#[rule(
    fact = ChildrenInCare,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 2441, line 2, column (d)",
)]
fn children_in_care(
    any: In<HasDependents>,
    paid: In<PaidForCare>,
    all: List<Dependent, dependent::CanBeInCare>,
) -> Eval<u32> {
    if !any.get()? || !paid.get()? {
        return Ok(0);
    }
    let count = all.only(dependent::CanBeInCare, |yes| yes).count()?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

#[rule(
    fact = CareCosts,
    scope = Return,
    years = 2023..,
    cite = "Form 2441, line 2, column (d)",
)]
fn care_costs(
    any: In<HasDependents>,
    paid: In<PaidForCare>,
    unusual: In<unhandled::UnusualCare>,
    unmatched: In<unhandled::UnmatchedCare>,
    twice: In<unhandled::UnmatchedCareBenefits>,
    dependents: In<unhandled::Dependents>,
    all: List<Dependent, dependent::CareCosts>,
) -> Eval<Money> {
    if !any.get()? || !paid.get()? {
        return Ok(Money::ZERO);
    }
    let costs = all.sum(dependent::CareCosts);
    let (costs, ..) = join(
        costs,
        join(
            join(unusual.get(), unmatched.get()),
            join(twice.get(), dependents.get()),
        ),
    )?;
    Ok(costs)
}

// Cents are added first, and only the total is rounded.
#[rule(
    fact = CareBenefits,
    scope = Return,
    years = 2023..,
    cite = "Form 2441, line 12; Instructions for Form 1040, Rounding Off to Whole Dollars",
)]
fn care_benefits(forms: List<W2s, w2s::DependentCareBenefits>) -> Eval<Money> {
    let total = forms.sum(w2s::DependentCareBenefits)?;
    Ok(total.round(DOLLAR, Rounding::HalfUp))
}

#[rule(
    fact = CareCostsIncurred,
    scope = Return,
    years = 2023..,
    cite = "Form 2441, line 16",
)]
fn care_costs_incurred(
    benefits: In<CareBenefits>,
    costs: In<facts::CareCostsIncurred>,
) -> Eval<Money> {
    if benefits.get()? == Money::ZERO {
        return Ok(Money::ZERO);
    }
    Ok(costs.get()?.round(DOLLAR, Rounding::HalfUp))
}

// Benefits over any of these amounts are taxable. Without a child in care, they all are.
#[rule(
    fact = found::UnusualCareBenefits,
    scope = Return,
    years = 2023..,
    cite = "Form 2441, lines 12 to 26; Instructions for Form 2441, line 1, columns (a) and (b)",
)]
fn unusual_care_benefits(
    most: Param<CareBenefitsLimit>,
    benefits: In<CareBenefits>,
    children: In<ChildrenInCare>,
    unusual: In<HasUnusualCareBenefits>,
    costs: In<CareCostsIncurred>,
    people: List<Person, person::EarnedIncomeForCare>,
) -> Eval<bool> {
    let (most, benefits) = read_all!(most, benefits)?;
    if benefits == Money::ZERO {
        return Ok(false);
    }
    if benefits > most || children.get()? == 0 {
        return Ok(true);
    }
    let lowest = people.smallest(person::EarnedIncomeForCare);
    any_known([
        lowest.map(|lowest| benefits > lowest.unwrap_or(Money::ZERO)),
        costs.get().map(|costs| benefits > costs),
        unusual.get(),
    ])
}

// What each child cost leaves out what the benefits paid. If it didn't, the credit would be too high.
#[rule(
    fact = found::UnmatchedCareBenefits,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 2441, line 2, column (d); Form 2441, lines 12, 16 and 30",
)]
fn unmatched_care_benefits(
    benefits: In<CareBenefits>,
    children: In<ChildrenInCare>,
    forms: List<W2s, w2s::DependentCareBenefits>,
    all: List<Dependent, dependent::CareCosts>,
    incurred: In<facts::CareCostsIncurred>,
) -> Eval<bool> {
    let (benefits, children) = read_all!(benefits, children)?;
    if benefits == Money::ZERO || children == 0 {
        return Ok(false);
    }
    let exact = forms.sum(w2s::DependentCareBenefits)?;
    let (costs, incurred) = join(all.sum(dependent::CareCosts), incurred.get())?;
    // More benefits than costs are taxable, which stops the return for a better reason. That compares
    // whole dollars, so this must too.
    let taxable = benefits > incurred.round(DOLLAR, Rounding::HalfUp);
    Ok(!taxable && costs > Money::ZERO && costs + exact > incurred)
}

#[rule(
    fact = CareCostsLimit,
    scope = Return,
    years = 2023..,
    cite = "Form 2441, lines 3 and 27",
)]
fn care_costs_limit(
    most_for_one: Param<CareCostsMostForOne>,
    most: Param<CareCostsMost>,
    children: In<ChildrenInCare>,
) -> Eval<Money> {
    let (most_for_one, most, children) = read_all!(most_for_one, most, children)?;
    Ok(match children {
        0 => Money::ZERO,
        1 => most_for_one,
        _ => most,
    })
}

#[rule(
    fact = CareLimitAfterBenefits,
    scope = Return,
    years = 2023..,
    cite = "Form 2441, lines 27 to 29",
)]
fn care_limit_after_benefits(limit: In<CareCostsLimit>, benefits: In<CareBenefits>) -> Eval<Money> {
    let (limit, benefits) = read_all!(limit, benefits)?;
    Ok((limit - benefits).max(Money::ZERO))
}

#[rule(
    fact = LimitedCareCosts,
    scope = Return,
    years = 2023..,
    cite = "Form 2441, lines 3 and 31",
)]
fn limited_care_costs(limit: In<CareLimitAfterBenefits>, costs: In<CareCosts>) -> Eval<Money> {
    let (limit, costs) = read_all!(limit, costs)?;
    Ok(costs.min(limit).round(DOLLAR, Rounding::HalfUp))
}

// Every other kind of earned income stops the return.
#[rule(
    fact = person::EarnedIncomeForCare,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 2441, lines 4 and 5",
)]
fn earned_income(
    forms: List<W2s, w2s::Wages>,
    profit: In<person::SelfEmploymentProfit>,
    half: In<person::HalfSelfEmploymentTax>,
) -> Eval<Money> {
    let (wages, (profit, half)) = join(forms.sum(w2s::Wages), read_all!(profit, half))?;
    Ok(wages.round(DOLLAR, Rounding::HalfUp) + profit - half)
}

// Read from the first person on the return, this is the amount for line 5: the spouse's, or their own
// if they don't file jointly.
#[rule(
    fact = person::OtherEarnedIncomeForCare,
    scope = Person,
    years = 2023..,
    cite = "Form 2441, line 5",
)]
fn other_earned_income(
    status: In<FilingStatus>,
    own: In<person::EarnedIncomeForCare>,
    all: In<super::EarnedIncomeForCare>,
) -> Eval<Money> {
    let (status, own) = read_all!(status, own)?;
    if status != FilingStatus::MarriedJoint {
        return Ok(own);
    }
    Ok(all.get()? - own)
}

#[rule(
    fact = super::EarnedIncomeForCare,
    scope = Return,
    years = 2023..,
    cite = "Form 2441, lines 4 and 5",
)]
fn all_earned_income(people: List<Person, person::EarnedIncomeForCare>) -> Eval<Money> {
    people.sum(person::EarnedIncomeForCare)
}

#[rule(
    fact = CareCostsThatCount,
    scope = Return,
    years = 2023..,
    cite = "Form 2441, line 6",
)]
fn care_costs_that_count(
    costs: In<LimitedCareCosts>,
    people: List<Person, person::EarnedIncomeForCare>,
) -> Eval<Money> {
    let costs = costs.get()?;
    if costs == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let lowest = people.smallest(person::EarnedIncomeForCare)?;
    Ok(costs.min(lowest.unwrap_or(Money::ZERO)).max(Money::ZERO))
}

// It falls by one for each step of income, or part of one.
#[rule(
    fact = CareCreditPercent,
    scope = Return,
    years = 2023..,
    cite = "Form 2441, lines 7 and 8",
)]
fn care_credit_percent(
    highest: Param<CareCreditHighestPercent>,
    lowest: Param<CareCreditLowestPercent>,
    falls_from: Param<CareCreditPercentFallsFrom>,
    step: Param<CareCreditIncomeStep>,
    agi: In<Agi>,
) -> Eval<u32> {
    let (mut percent, lowest, mut top, step) = read_all!(highest, lowest, falls_from, step)?;
    let agi = agi.get()?;
    while percent > lowest && agi > top {
        percent -= 1;
        top = top + step;
    }
    Ok(percent)
}

#[rule(
    fact = CareCreditBeforeLimit,
    scope = Return,
    years = 2023..,
    cite = "Form 2441, lines 9a and 9c",
)]
fn care_credit_before_limit(
    costs: In<CareCostsThatCount>,
    percent: In<CareCreditPercent>,
) -> Eval<Money> {
    let costs = costs.get()?;
    if costs == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let rate = Rate::billionths(i64::from(percent.get()?) * 10_000_000);
    Ok((costs * rate).round(DOLLAR, Rounding::HalfUp))
}

#[rule(
    fact = TaxForCareCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 2441, line 10; Instructions for Form 2441, Credit Limit Worksheet",
)]
fn tax_for_care_credit(tax: In<TaxBeforeCredits>, foreign: In<ForeignTaxCredit>) -> Eval<Money> {
    let (tax, foreign) = read_all!(tax, foreign)?;
    Ok((tax - foreign).max(Money::ZERO))
}

#[rule(
    fact = CareCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 2441, line 11; Schedule 3 (Form 1040), line 2",
)]
fn care_credit(credit: In<CareCreditBeforeLimit>, tax: In<TaxForCareCredit>) -> Eval<Money> {
    let credit = credit.get()?;
    if credit == Money::ZERO {
        return Ok(Money::ZERO);
    }
    Ok(credit.min(tax.get()?))
}

pub const RULES: &[Rule] = &[
    CAN_BE_IN_CARE,
    COSTS_FOR_ONE,
    COSTS_SHOWN,
    AMOUNT_SHOWN,
    UNUSUAL_CARE,
    UNMATCHED_CARE,
    CHILDREN_IN_CARE,
    CARE_COSTS,
    CARE_BENEFITS,
    CARE_COSTS_INCURRED,
    UNUSUAL_CARE_BENEFITS,
    UNMATCHED_CARE_BENEFITS,
    CARE_COSTS_LIMIT,
    CARE_LIMIT_AFTER_BENEFITS,
    LIMITED_CARE_COSTS,
    EARNED_INCOME,
    OTHER_EARNED_INCOME,
    ALL_EARNED_INCOME,
    CARE_COSTS_THAT_COUNT,
    CARE_CREDIT_PERCENT,
    CARE_CREDIT_BEFORE_LIMIT,
    TAX_FOR_CARE_CREDIT,
    CARE_CREDIT,
];

#[cfg(test)]
mod tests;
