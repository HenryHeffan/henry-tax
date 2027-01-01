//! The state and city credits for what someone paid for childcare (Form IT-216).
//!
//! The state gives a share of what the federal credit would be with higher limits and without regard
//! to federal tax. Both credits are paid out even when there is no tax.

use super::city::{CareCostsUnder4, Resident};
use super::numbers::{
    CareCostsMost, CareCreditRates, CityCareCreditFirstBirthYear, CityCareCreditIncomeLimit,
    CityCareCreditRates,
};
use super::{
    Agi, AllInCareAreDependents, CareCosts, CareCostsThatCount, CareCredit, CareCreditBeforeLimit,
    CareCreditRate, CareCredits, CareLimitAfterBenefits, LimitedCareCosts, city, found, needs,
    unhandled,
};
use crate::engine::{
    Dependent, Eval, In, List, Money, Param, Person, Rate, Return, RoundTo, Rounding, Rule,
    Schedule, join, read_all, rule,
};
use crate::facts::dependent::BirthDate;
use crate::facts::new_york::HasBuildAmericaInterest;
use crate::us;

const HUNDRED: Money = Money::dollars(100);

// A federal gap stops this too. The form has whole dollars for each child, and adds those.
#[rule(
    fact = CareCosts,
    scope = Return,
    years = 2023..,
    cite = "Form IT-216, lines 3 and 3a; Instructions for Form IT-216, line 3, column E",
)]
fn care_costs(
    federal: In<us::CareCosts>,
    late: In<us::unhandled::LateNumber>,
    all: List<Dependent, us::dependent::CareCostsShown>,
) -> Eval<Money> {
    if federal.get()? == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let (costs, _) = join(all.sum(us::dependent::CareCostsShown), late.get())?;
    Ok(costs)
}

// The benefits are all tax-free, or the federal return stops.
#[rule(
    fact = CareLimitAfterBenefits,
    scope = Return,
    years = 2023..,
    cite = "Form IT-216, line 5; Instructions for Form IT-216, Worksheet 1, lines 12 to 14",
)]
fn care_limit_after_benefits(
    most: Param<CareCostsMost>,
    children: In<us::ChildrenInCare>,
    benefits: In<us::CareBenefits>,
) -> Eval<Money> {
    let (most, children, benefits) = read_all!(most, children, benefits)?;
    if children == 0 {
        return Ok(Money::ZERO);
    }
    let most = most.at(Money::dollars(children.into()));
    let most = most.round(RoundTo::Dollar, Rounding::HalfUp);
    Ok((most - benefits).max(Money::ZERO))
}

#[rule(
    fact = LimitedCareCosts,
    scope = Return,
    years = 2023..,
    cite = "Form IT-216, lines 3b and 5; Instructions for Form IT-216, Worksheet 1, lines 15 and 16",
)]
fn limited_care_costs(costs: In<CareCosts>, limit: In<CareLimitAfterBenefits>) -> Eval<Money> {
    let (costs, limit) = read_all!(costs, limit)?;
    Ok(costs.min(limit))
}

#[rule(
    fact = CareCostsThatCount,
    scope = Return,
    years = 2023..,
    cite = "Form IT-216, lines 6 to 8; Instructions for Form IT-216, Earned income",
)]
fn care_costs_that_count(
    costs: In<LimitedCareCosts>,
    people: List<Person, us::person::EarnedIncomeForCare>,
) -> Eval<Money> {
    let costs = costs.get()?;
    if costs == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let lowest = people.smallest(us::person::EarnedIncomeForCare)?;
    Ok(costs.min(lowest.unwrap_or(Money::ZERO)).max(Money::ZERO))
}

#[rule(
    fact = CareCreditBeforeLimit,
    scope = Return,
    years = 2023..,
    cite = "Form IT-216, lines 9 to 12; Tax Law section 606(c)(1)",
)]
fn care_credit_before_limit(
    costs: In<CareCostsThatCount>,
    percent: In<us::CareCreditPercent>,
) -> Eval<Money> {
    let costs = costs.get()?;
    if costs == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let rate = Rate::billionths(i64::from(percent.get()?) * 10_000_000);
    Ok((costs * rate).round(RoundTo::Dollar, Rounding::HalfUp))
}

// The printed tables have three decimals, which is a tenth of a dollar for each $100.
fn share_at(table: Schedule, income: Money) -> Rate {
    let cents = table
        .at(income.max(Money::ZERO))
        .round(RoundTo::Cent, Rounding::HalfUp);
    Rate::ratio(cents, HUNDRED, 3, Rounding::HalfUp).unwrap_or(Rate::ZERO)
}

#[rule(
    fact = CareCreditRate,
    scope = Return,
    years = 2023..,
    cite = "Form IT-216, line 13; Instructions for Form IT-216, New York State child and dependent care credit limitation table",
)]
fn care_credit_rate(for_each_hundred: Param<CareCreditRates>, agi: In<Agi>) -> Eval<Rate> {
    let (table, agi) = read_all!(for_each_hundred, agi)?;
    Ok(share_at(table, agi))
}

#[rule(fact = CareCredit, scope = Return, years = 2023.., cite = "Form IT-216, line 14")]
fn care_credit(credit: In<CareCreditBeforeLimit>, rate: In<CareCreditRate>) -> Eval<Money> {
    let credit = credit.get()?;
    if credit == Money::ZERO {
        return Ok(Money::ZERO);
    }
    Ok((credit * rate.get()?).round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = CareCostsUnder4,
    scope = Return,
    years = 2023..,
    cite = "Form IT-216, line 23; Instructions for Form IT-216, New York City credit",
)]
fn care_costs_under_4(
    limit: Param<CityCareCreditIncomeLimit>,
    first: Param<CityCareCreditFirstBirthYear>,
    credit: In<CareCredit>,
    resident: In<Resident>,
    agi: In<us::Agi>,
    all: List<Dependent, (BirthDate, us::dependent::CareCostsShown)>,
) -> Eval<Money> {
    let (limit, first) = read_all!(limit, first)?;
    if credit.get()? == Money::ZERO || !resident.get()? || agi.get()? > limit {
        return Ok(Money::ZERO);
    }
    all.only(BirthDate, |born| u32::from(born.year()) >= first)
        .sum(us::dependent::CareCostsShown)
}

// Only asked if the credit would be different without any of the interest.
#[rule(
    fact = found::BuildAmericaInterest,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-216, New York City credit, Note, and New York City child and dependent care credit limitation table",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "it is only asked about when all of these make it matter"
)]
fn build_america_interest(
    for_each_hundred: Param<CityCareCreditRates>,
    first: Param<CityCareCreditFirstBirthYear>,
    credit: In<CareCredit>,
    resident: In<Resident>,
    agi: In<us::Agi>,
    interest: In<us::TaxableInterest>,
    from_bonds: In<HasBuildAmericaInterest>,
    all: List<Dependent, (BirthDate, us::dependent::CareCostsShown)>,
) -> Eval<bool> {
    let (table, first) = read_all!(for_each_hundred, first)?;
    if credit.get()? == Money::ZERO || !resident.get()? {
        return Ok(false);
    }
    let (agi, interest) = read_all!(agi, interest)?;
    if share_at(table, agi) == share_at(table, agi - interest) {
        return Ok(false);
    }
    let costs = all
        .only(BirthDate, |born| u32::from(born.year()) >= first)
        .sum(us::dependent::CareCostsShown)?;
    if costs == Money::ZERO {
        return Ok(false);
    }
    from_bonds.get()
}

#[rule(
    fact = city::CareCredit,
    scope = Return,
    years = 2023..,
    cite = "Form IT-216, line 24; Instructions for Form IT-216, Worksheet 2, lines 1 to 7",
)]
fn city_care_credit(
    for_each_hundred: Param<CityCareCreditRates>,
    under_4: In<CareCostsUnder4>,
    costs: In<CareCosts>,
    credit: In<CareCredit>,
    agi: In<us::Agi>,
    bonds: In<unhandled::BuildAmericaInterest>,
) -> Eval<Money> {
    let (table, under_4, _) = read_all!(for_each_hundred, under_4, bonds)?;
    if under_4 == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let (costs, credit, agi) = read_all!(costs, credit, agi)?;
    let share = Rate::ratio(under_4, costs, 4, Rounding::HalfUp).unwrap_or(Rate::ZERO);
    // The worksheet doesn't say how to round line 5. Whole dollars are for the forms that are sent
    // (Instructions for Form IT-201, Entering whole dollar amounts), and this worksheet isn't.
    let for_them = (credit * share).round(RoundTo::Cent, Rounding::HalfUp);
    Ok((for_them * share_at(table, agi)).round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = CareCredits,
    scope = Return,
    years = 2023..,
    cite = "Form IT-216, line 25; Form IT-201, line 64",
)]
fn care_credits(state: In<CareCredit>, in_city: In<city::CareCredit>) -> Eval<Money> {
    let (state, in_city) = read_all!(state, in_city)?;
    Ok(state + in_city)
}

#[rule(
    fact = needs::It216,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-216, How to claim the credit",
)]
fn needs_it216(credits: In<CareCredits>) -> Eval<bool> {
    Ok(credits.get()? != Money::ZERO)
}

// A child whom the other parent claims counts for the credit, but not for an exemption.
#[rule(
    fact = AllInCareAreDependents,
    scope = Return,
    years = 2023..,
    cite = "Form IT-216, line 4",
)]
fn all_in_care_are_dependents(
    any: In<us::found::ListedDependents>,
    all: List<Dependent, (us::dependent::CanBeInCare, us::dependent::Counts)>,
) -> Eval<bool> {
    if !any.get()? {
        return Ok(false);
    }
    all.only(us::dependent::CanBeInCare, |yes| yes)
        .any(us::dependent::Counts, |counts| !counts)
        .map(|other| !other)
}

pub const RULES: &[Rule] = &[
    ALL_IN_CARE_ARE_DEPENDENTS,
    CARE_COSTS,
    CARE_LIMIT_AFTER_BENEFITS,
    LIMITED_CARE_COSTS,
    CARE_COSTS_THAT_COUNT,
    CARE_CREDIT_BEFORE_LIMIT,
    CARE_CREDIT_RATE,
    CARE_CREDIT,
    CARE_COSTS_UNDER_4,
    BUILD_AMERICA_INTEREST,
    CITY_CARE_CREDIT,
    CARE_CREDITS,
    NEEDS_IT216,
];

#[cfg(test)]
mod tests;
