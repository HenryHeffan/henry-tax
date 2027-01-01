//! New York City tax and credits, which only apply to city residents.

use std::num::NonZeroU32;

use super::city::{
    HouseholdCredit, IncomeTax, Resident, SchoolCredit, SchoolCreditRateReduction, TaxAfterCredits,
};
use super::numbers::{
    CityHouseholdCreditEach, CityHouseholdCreditJoint, CityHouseholdCreditSingle, CitySchoolCredit,
    CitySchoolCreditIncomeLimit, CitySchoolCreditRates, CitySchoolCreditRatesIncomeLimit,
    CityTaxRates, TaxTableLimit,
};
use super::state::for_household;
use super::unhandled::{
    BondsInHouseholdCredit, MixedCityResidence, PartYearCityResident, PossibleCityResident,
};
use super::{FamilySize, TaxableIncome, city};
use crate::engine::{
    Eval, In, List, Money, Param, Person, Return, RoundTo, Rounding, Rule, Schedule, join,
    read_all, rule,
};
use crate::facts::FilingStatus;
use crate::facts::new_york_person::CityResidence;
use crate::us;
use crate::us::found::ClaimedBySomeone;
use crate::us::unhandled::OtherStatus;

#[rule(
    fact = Resident,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 47",
)]
fn resident(
    people: List<Person, CityResidence>,
    part_year: In<PartYearCityResident>,
    possible: In<PossibleCityResident>,
    mixed: In<MixedCityResidence>,
) -> Eval<bool> {
    let all_year = people.any(CityResidence, |city| {
        city == crate::facts::CityResidence::AllYear
    });
    let gaps = join(join(part_year.get(), possible.get()), mixed.get());
    join(all_year, gaps).map(|(all_year, _)| all_year)
}

// It is New York taxable income, except for some people who itemize.
#[rule(
    fact = city::TaxableIncome,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 47",
)]
fn city_taxable_income(resident: In<Resident>, taxable: In<TaxableIncome>) -> Eval<Money> {
    if !resident.get()? {
        return Ok(Money::ZERO);
    }
    taxable.get()
}

#[rule(
    fact = IncomeTax,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 47a",
)]
fn income_tax(
    rates: Param<CityTaxRates>,
    table_limit: Param<TaxTableLimit>,
    resident: In<Resident>,
    taxable: In<city::TaxableIncome>,
    status: In<FilingStatus>,
) -> Eval<Money> {
    if !resident.get()? {
        return Ok(Money::ZERO);
    }
    let (rates, table_limit, taxable, status) = read_all!(rates, table_limit, taxable, status)?;
    Ok(tax_on(taxable, rates(status), table_limit))
}

/// Below the limit this is what the printed table shows: the tax on the middle of its row. It
/// comes from the printed schedule, whose amounts are rounded.
fn tax_on(taxable: Money, rates: Schedule, table_limit: Money) -> Money {
    let amount = if taxable < table_limit {
        middle_of_row(taxable)
    } else {
        taxable
    };
    rates.at(amount).round(RoundTo::Dollar, Rounding::HalfUp)
}

/// The middle of a row in the city's table. Rows are $50 wide, but the first is split at $18 and
/// $25.
fn middle_of_row(taxable: Money) -> Money {
    const FIFTY: RoundTo = RoundTo::Dollars(NonZeroU32::MIN.saturating_add(49));
    if taxable < Money::dollars(18) {
        Money::dollars(9)
    } else if taxable < Money::dollars(25) {
        Money::cents(2_150)
    } else if taxable < Money::dollars(50) {
        Money::cents(3_750)
    } else {
        taxable.round(FIFTY, Rounding::Down) + Money::dollars(25)
    }
}

#[rule(
    fact = HouseholdCredit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 48, tables 4 and 5",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each part of the printed tables"
)]
fn household_credit(
    single: Param<CityHouseholdCreditSingle>,
    joint: Param<CityHouseholdCreditJoint>,
    each: Param<CityHouseholdCreditEach>,
    status: In<FilingStatus>,
    family: In<FamilySize>,
    resident: In<Resident>,
    federal_agi: In<us::Agi>,
    other_status: In<OtherStatus>,
    claimed: In<ClaimedBySomeone>,
    bonds: In<BondsInHouseholdCredit>,
) -> Eval<Money> {
    if !resident.get()? || claimed.get()? {
        return Ok(Money::ZERO);
    }
    let (single, joint, each) = read_all!(single, joint, each)?;
    let (status, family, federal_agi, ..) =
        read_all!(status, family, federal_agi, other_status, bonds)?;
    Ok(for_household(
        status,
        family,
        federal_agi,
        single,
        joint,
        each,
    ))
}

#[rule(
    fact = city::TaxAfterHouseholdCredit,
    scope = Return,
    years = 2023..,
    cite = "Form IT-201, lines 49 to 52",
)]
fn tax_after_household_credit(tax: In<IncomeTax>, credit: In<HouseholdCredit>) -> Eval<Money> {
    let (tax, credit) = read_all!(tax, credit)?;
    Ok((tax - credit).max(Money::ZERO))
}

// We don't handle the other city taxes and credits on lines 50, 51 and 53.
#[rule(
    fact = TaxAfterCredits,
    scope = Return,
    years = 2023..,
    cite = "Form IT-201, lines 53 and 54",
)]
fn tax_after_credits(tax: In<city::TaxAfterHouseholdCredit>) -> Eval<Money> {
    tax.get()
}

// Income here is federal AGI without what came from an IRA.
#[rule(
    fact = SchoolCredit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 69, table 1",
)]
fn school_credit(
    amount: Param<CitySchoolCredit>,
    limit: Param<CitySchoolCreditIncomeLimit>,
    resident: In<Resident>,
    status: In<FilingStatus>,
    agi: In<us::Agi>,
    iras: In<us::IraDistributions>,
    claimed: In<ClaimedBySomeone>,
) -> Eval<Money> {
    if !resident.get()? || claimed.get()? {
        return Ok(Money::ZERO);
    }
    let (amount, limit, status, agi, iras) = read_all!(amount, limit, status, agi, iras)?;
    let income = agi - iras;
    Ok(if income > limit {
        Money::ZERO
    } else {
        amount(status)
    })
}

#[rule(
    fact = SchoolCreditRateReduction,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 69a",
)]
#[expect(clippy::too_many_arguments, reason = "two kinds of income and a table")]
fn school_credit_rate_reduction(
    rates: Param<CitySchoolCreditRates>,
    limit: Param<CitySchoolCreditRatesIncomeLimit>,
    resident: In<Resident>,
    status: In<FilingStatus>,
    agi: In<us::Agi>,
    iras: In<us::IraDistributions>,
    taxable: In<TaxableIncome>,
    claimed: In<ClaimedBySomeone>,
) -> Eval<Money> {
    if !resident.get()? || claimed.get()? {
        return Ok(Money::ZERO);
    }
    let ((rates, limit, status, taxable), (agi, iras)) = join(
        read_all!(rates, limit, status, taxable),
        read_all!(agi, iras),
    )?;
    let income = agi - iras;
    Ok(if income > limit {
        Money::ZERO
    } else {
        rates(status)
            .at(taxable)
            .round(RoundTo::Dollar, Rounding::HalfUp)
    })
}

pub const RULES: &[Rule] = &[
    RESIDENT,
    CITY_TAXABLE_INCOME,
    INCOME_TAX,
    HOUSEHOLD_CREDIT,
    TAX_AFTER_HOUSEHOLD_CREDIT,
    TAX_AFTER_CREDITS,
    SCHOOL_CREDIT,
    SCHOOL_CREDIT_RATE_REDUCTION,
];

#[cfg(test)]
mod tests;
