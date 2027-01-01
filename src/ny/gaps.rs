//! New York law that we don't handle yet, and what detects it.

use super::{OtherChanges, RefundableCredits, UseTax, found, unhandled};
use crate::engine::{Money, Rule, unsupported};
use crate::facts;

unsupported! {
    fact = OtherChanges,
    years = 2023..,
    applies_if = facts::new_york::HasOtherChanges,
    otherwise = Money::ZERO,
    effect = Unclear,
    reason = "We can't work out other New York additions and subtractions yet.",
}

unsupported! {
    fact = UseTax,
    years = 2023..,
    applies_if = facts::new_york::OwesUseTax,
    otherwise = Money::ZERO,
    effect = MayUnderpay,
    reason = "We can't work out sales and use tax yet.",
}

unsupported! {
    fact = RefundableCredits,
    years = 2023..,
    applies_if = facts::new_york::HasOtherCredits,
    otherwise = Money::ZERO,
    effect = MayOverpay,
    reason = "We can't work out other New York credits yet.",
}

unsupported! {
    fact = unhandled::MobilityTax,
    years = 2023..,
    applies_if = found::MobilityTax,
    otherwise = false,
    effect = MayUnderpay,
    reason = "People who earn more than $50,000 from their own business in or near New York City owe the Metropolitan Commuter Transportation Mobility Tax. We can't work it out yet.",
}

unsupported! {
    fact = unhandled::BondsInHouseholdCredit,
    years = 2023..,
    applies_if = found::BondsInHouseholdCredit,
    otherwise = false,
    effect = MayOverpay,
    reason = "New York leaves out interest from Build America Bonds when it works out the household credit. We can't do that yet.",
}

unsupported! {
    fact = unhandled::BondsInChildCredit,
    years = 2023..=2024,
    applies_if = found::BondsInChildCredit,
    otherwise = false,
    effect = MayOverpay,
    reason = "New York leaves out interest from Build America Bonds when it works out its credit for children. We can't do that yet.",
}

unsupported! {
    fact = unhandled::BuildAmericaInterest,
    years = 2023..,
    applies_if = found::BuildAmericaInterest,
    otherwise = false,
    effect = MayOverpay,
    reason = "New York City leaves out interest from Build America Bonds when it works out its credit for childcare. We can't do that yet.",
}

unsupported! {
    fact = unhandled::NotResidentAllYear,
    years = 2023..,
    applies_if = found::NotResidentAllYear,
    otherwise = false,
    effect = Unclear,
    reason = "We only handle people who were New York State residents all year.",
}

unsupported! {
    fact = unhandled::PartYearCityResident,
    years = 2023..,
    applies_if = found::PartYearCityResident,
    otherwise = false,
    effect = Unclear,
    reason = "We only handle people who were New York City residents all year, or not at all.",
}

unsupported! {
    fact = unhandled::PossibleCityResident,
    years = 2023..,
    applies_if = found::PossibleCityResident,
    otherwise = false,
    effect = MayUnderpay,
    reason = "You may count as a New York City resident, because you had a home there and spent 184 days or more in the city.",
}

unsupported! {
    fact = unhandled::MixedCityResidence,
    years = 2023..,
    applies_if = found::MixedCityResidence,
    otherwise = false,
    effect = Unclear,
    reason = "We can't yet handle a couple when only one of them lived in New York City all year.",
}

unsupported! {
    fact = unhandled::Yonkers,
    years = 2023..,
    applies_if = found::Yonkers,
    otherwise = false,
    effect = MayUnderpay,
    reason = "We can't work out the Yonkers taxes yet.",
}

unsupported! {
    fact = unhandled::OtherState,
    years = 2023..,
    applies_if = found::OtherState,
    otherwise = false,
    effect = MayOverpay,
    reason = "We can only work out the credit for tax paid to another state in simple cases: states that each taxed different pay, which New York also taxes, and no more of it than box 1 of your W-2s shows. We can't do it for a 1099 from another state yet.",
}

unsupported! {
    fact = unhandled::AddedBack,
    years = 2023..,
    applies_if = found::AddedBack,
    otherwise = false,
    effect = MayUnderpay,
    reason = "New York taxes an amount in box 14 of a W-2 that the federal return leaves out.",
}

unsupported! {
    fact = unhandled::BondFundDividends,
    years = 2023..,
    applies_if = found::BondDividendsOverTotal,
    otherwise = false,
    effect = MayUnderpay,
    reason = "You said that more of your dividends come from bonds than box 1a of your 1099-DIVs shows in all. Check the amount.",
}

unsupported! {
    fact = unhandled::UnclearPension,
    years = 2023..,
    applies_if = found::UnclearPension,
    otherwise = false,
    effect = MayOverpay,
    reason = "New York may not tax some of your retirement income, but we can't tell how much. That happens in the year you turn 59½, for an IRA that holds money from a government pension, and for payments that aren't an IRA, a pension or regular payments from a plan at work.",
}

unsupported! {
    fact = unhandled::WithheldOn1099s,
    years = 2023..,
    applies_if = found::WithheldOn1099s,
    otherwise = false,
    effect = MayOverpay,
    reason = "We can't yet count state tax withheld from interest or dividends, or local tax withheld from retirement payments.",
}

// The instructions name citizens, nationals and people with a taxpayer identification number, but
// the state's website only asks for a number.
unsupported! {
    fact = unhandled::NoncitizenChild,
    years = 2025..,
    applies_if = found::NoncitizenChild,
    otherwise = false,
    effect = MayOverpay,
    reason = "New York isn't clear about whether its child credit covers a child with a Social Security number who isn't a US citizen or national, so we can't work it out.",
}

unsupported! {
    fact = unhandled::ReleasedChild,
    years = 2023..=2024,
    applies_if = found::ReleasedChild,
    otherwise = false,
    effect = MayOverpay,
    reason = "New York's instructions say that a child must have lived with you for its child credit, but also to count each child who qualifies for the federal credit. They aren't clear about a child whom you claim with Form 8332, so we can't work it out.",
}

// The form asks whether a federal credit was claimed, but the law gives a share of what was allowed
// under the old federal rules.
unsupported! {
    fact = unhandled::UnclearFederalClaim,
    years = 2023..=2024,
    applies_if = found::UnclearFederalClaim,
    otherwise = false,
    effect = MayOverpay,
    reason = "Your federal credit for your children came to $0. New York isn't clear about whether that counts as claiming it, which changes its own child credit, so we can't work it out.",
}

pub const RULES: &[Rule] = &[
    MOBILITY_TAX,
    BONDS_IN_HOUSEHOLD_CREDIT,
    BONDS_IN_CHILD_CREDIT,
    BUILD_AMERICA_INTEREST,
    NONCITIZEN_CHILD,
    RELEASED_CHILD,
    UNCLEAR_FEDERAL_CLAIM,
    OTHER_CHANGES,
    USE_TAX,
    REFUNDABLE_CREDITS,
    NOT_RESIDENT_ALL_YEAR,
    PART_YEAR_CITY_RESIDENT,
    POSSIBLE_CITY_RESIDENT,
    MIXED_CITY_RESIDENCE,
    YONKERS,
    OTHER_STATE,
    ADDED_BACK,
    BOND_FUND_DIVIDENDS,
    UNCLEAR_PENSION,
    WITHHELD_ON1099S,
];
