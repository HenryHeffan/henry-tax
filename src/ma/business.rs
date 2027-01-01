//! Massachusetts Schedule C.
//!
//! It has the same lines as the federal one, in another order. It differs in what some of them allow,
//! and the return stops for each of those: most when the federal return does, and the rest here.

use super::unhandled::UnusualBusiness;
use super::{BusinessIncome, own_business};
use crate::engine::{Eval, In, Money, Return, Rule, read_all, rule};
use crate::facts::{Businesses, HasSelfEmployment};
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

pub const RULES: &[Rule] = &[COMMISSIONS_AND_LABOR, ALL_RENT, BUSINESS_INCOME];
