//! Massachusetts Schedule C.
//!
//! It has the same lines as the federal one, in another order. It differs in what some of them allow,
//! and the return stops for each of those: most when the federal return does, and the rest here.
//! What a home office counts for is the same by the simplified method, as mass.gov says under Massachusetts
//! Business and Professional Income Schedule C Reporting, Home Office Deduction.

use super::numbers::{RentDeductionLimit, RentShare};
use super::unhandled::UnusualBusiness;
use super::{BusinessIncome, Rent, found, own_business};
use crate::engine::{
    Eval, In, List, Money, Param, Rate, Return, RoundTo, Rounding, Rule, join, read_all, rule,
};
use crate::facts::{Businesses, HasSelfEmployment, businesses, massachusetts};
use crate::us;
use crate::us::business;

#[rule(
    fact = own_business::CommissionsAndLabor,
    scope = Businesses,
    years = 2023..,
    cite = "Massachusetts Schedule C, line 9",
)]
fn commissions_and_labor(
    commissions: In<business::Commissions>,
    labor: In<business::ContractLabor>,
) -> Eval<Money> {
    let (commissions, labor) = read_all!(commissions, labor)?;
    Ok(commissions + labor)
}

#[rule(
    fact = own_business::AllRent,
    scope = Businesses,
    years = 2023..,
    cite = "Massachusetts Schedule C, line 18",
)]
fn all_rent(equipment: In<business::EquipmentRent>, other: In<business::Rent>) -> Eval<Money> {
    let (equipment, other) = read_all!(equipment, other)?;
    Ok(equipment + other)
}

// The size of the home is only asked of someone who pays rent and has an office in it.
#[rule(
    fact = own_business::OfficeRent,
    scope = Businesses,
    years = 2023..,
    cite = "830 CMR 62.3.1(3), What Constitutes Rent",
)]
fn office_rent(
    rent: In<Rent>,
    has: In<businesses::UsesHomeOffice>,
    office: In<businesses::OfficeSquareFeet>,
    home: In<businesses::HomeSquareFeet>,
) -> Eval<Money> {
    let (rent, has) = read_all!(rent, has)?;
    if rent == Money::ZERO || !has {
        return Ok(Money::ZERO);
    }
    let (office, home) = read_all!(office, home)?;
    let (office, home) = (office.min(home), home);
    let size = |feet: u32| Money::dollars(i64::from(feet));
    // All of it, if the home has no size.
    let share = Rate::ratio(size(office), size(home), 4, Rounding::Up);
    Ok(share.map_or(rent, |share| {
        (rent * share).round(RoundTo::Dollar, Rounding::Up)
    }))
}

// Rent is for premises that are "occupied as a principal residence", and nothing says whether a part
// that is only an office is. mass.gov says that the real costs of a home office aren't deductible with
// the simplified method, but not whether that includes this. It doesn't matter when the rest is enough
// for the whole deduction. With a roommate we don't know how much of the rent the office is.
#[rule(
    fact = found::UnclearRent,
    scope = Return,
    years = 2023..,
    cite = "830 CMR 62.3.1(3), What Constitutes Rent; Form 1 Instructions, line 14",
)]
fn unclear_rent(
    share: Param<RentShare>,
    limit: Param<RentDeductionLimit>,
    any: In<HasSelfEmployment>,
    rent: In<Rent>,
    shared: In<massachusetts::SharedRent>,
    offices: List<Businesses, own_business::OfficeRent>,
) -> Eval<bool> {
    let (any, rent) = read_all!(any, rent)?;
    if !any || rent == Money::ZERO {
        return Ok(false);
    }
    let ((share, limit), offices) = join(
        read_all!(share, limit),
        offices.sum(own_business::OfficeRent),
    )?;
    let rest = ((rent - offices) * share).round(RoundTo::Dollar, Rounding::HalfUp);
    if offices == Money::ZERO {
        return Ok(false);
    }
    Ok(rest < limit || shared.get()?)
}

// Nobody without a business is asked whether it is unusual. The federal return stops for a loss.
#[rule(
    fact = BusinessIncome,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 6a; Massachusetts Schedule C, line 37",
)]
fn business_income(
    any: In<HasSelfEmployment>,
    federal: In<us::BusinessIncome>,
    unusual: In<UnusualBusiness>,
) -> Eval<Money> {
    if !any.get()? {
        return Ok(Money::ZERO);
    }
    let (profit, _) = read_all!(federal, unusual)?;
    Ok(profit)
}

pub const RULES: &[Rule] = &[
    COMMISSIONS_AND_LABOR,
    ALL_RENT,
    OFFICE_RENT,
    UNCLEAR_RENT,
    BUSINESS_INCOME,
];
