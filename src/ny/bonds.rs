//! Where interest on Build America Bonds could change a credit. New York takes it off federal income
//! for some of them. The one for childcare is in `care`.

use super::child_credit_parts::{Children, IncomeOverLimit};
use super::city::Resident;
use super::numbers::{
    CityHouseholdCreditEach, CityHouseholdCreditJoint, CityHouseholdCreditSingle,
    HouseholdCreditEach, HouseholdCreditJoint, HouseholdCreditSingle,
};
use super::state::for_household;
use super::{FamilySize, found};
use crate::engine::{Eval, In, Money, Param, Return, Rule, read_all, rule};
use crate::facts::FilingStatus;
use crate::facts::new_york::HasBuildAmericaInterest;
use crate::us;

// Only asked if either credit would be different without any of the interest.
#[rule(
    fact = found::BondsInHouseholdCredit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, lines 40 and 48, household credit tables, Note 1",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each part of the printed tables"
)]
fn bonds_in_household_credit(
    single: Param<HouseholdCreditSingle>,
    joint: Param<HouseholdCreditJoint>,
    each: Param<HouseholdCreditEach>,
    city_single: Param<CityHouseholdCreditSingle>,
    city_joint: Param<CityHouseholdCreditJoint>,
    city_each: Param<CityHouseholdCreditEach>,
    interest: In<us::TaxableInterest>,
    agi: In<us::Agi>,
    status: In<FilingStatus>,
    family: In<FamilySize>,
    resident: In<Resident>,
    from_bonds: In<HasBuildAmericaInterest>,
) -> Eval<bool> {
    let interest = interest.get()?;
    if interest == Money::ZERO {
        return Ok(false);
    }
    let (agi, status, family) = read_all!(agi, status, family)?;
    let (single, joint, each) = read_all!(single, joint, each)?;
    let credit = |agi| for_household(status, family, agi, single, joint, each);
    let mut matters = credit(agi) != credit(agi - interest);
    if !matters {
        let (single, joint, each) = read_all!(city_single, city_joint, city_each)?;
        let credit = |agi| for_household(status, family, agi, single, joint, each);
        // The state's credit doesn't wait for this unless it matters.
        matters = credit(agi) != credit(agi - interest) && resident.get()?;
    }
    if !matters {
        return Ok(false);
    }
    from_bonds.get()
}

// From 2025, the instructions use line 19 as it is.
#[rule(
    fact = found::BondsInChildCredit,
    scope = Return,
    years = 2023..=2024,
    cite = "Instructions for Form IT-213, line 3, and Worksheet A, line 2",
)]
fn bonds_in_child_credit(
    children: In<Children>,
    interest: In<us::TaxableInterest>,
    over: In<IncomeOverLimit>,
    from_bonds: In<HasBuildAmericaInterest>,
) -> Eval<bool> {
    if children.get()? == 0 || interest.get()? == Money::ZERO || over.get()? == Money::ZERO {
        return Ok(false);
    }
    from_bonds.get()
}

pub const RULES: &[Rule] = &[BONDS_IN_HOUSEHOLD_CREDIT, BONDS_IN_CHILD_CREDIT];

#[cfg(test)]
mod tests;
