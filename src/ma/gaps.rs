//! Massachusetts law that we don't handle yet, and what detects it.

use super::{found, unhandled};
use crate::engine::{Rule, unsupported};
use crate::facts;
use crate::us;

unsupported! {
    fact = unhandled::NotResidentAllYear,
    years = 2023..,
    applies_if = found::NotResidentAllYear,
    otherwise = false,
    effect = Unclear,
    reason = "We only handle people who were Massachusetts residents all year.",
}

unsupported! {
    fact = unhandled::OtherState,
    years = 2023..,
    applies_if = found::OtherState,
    otherwise = false,
    effect = MayOverpay,
    reason = "We can't work out the credit for tax paid to another state yet.",
}

unsupported! {
    fact = unhandled::UnclearWages,
    years = 2023..,
    applies_if = found::UnclearWages,
    otherwise = false,
    effect = Unclear,
    reason = "The Massachusetts wages on a W-2 (box 16) aren't its federal wages (box 1) plus what box 14 says you paid into a public pension, and we can't tell why.",
}

// The rules for this income leave such money out, so going on without it could give too little tax.
unsupported! {
    fact = unhandled::UnclearRetirement,
    years = 2023..,
    applies_if = found::UnclearRetirement,
    otherwise = false,
    effect = Unclear,
    reason = "Massachusetts may not tax all of your retirement money, but we can't tell how much. That happens for money that it already taxed when it was paid in, for a pension from another state, and for an IRA that holds money from a government pension.",
}

unsupported! {
    fact = unhandled::TaxExemptInterest,
    years = 2023..,
    applies_if = found::TaxExemptInterest,
    otherwise = false,
    effect = MayUnderpay,
    reason = "Massachusetts taxes interest from other states' bonds but not from its own, and we can't tell them apart yet.",
}

unsupported! {
    fact = unhandled::BondFundDividends,
    years = 2023..,
    applies_if = found::BondFundDividends,
    otherwise = false,
    effect = MayOverpay,
    reason = "Massachusetts doesn't tax dividends that come from US government bonds or its own, and we can't leave them out yet.",
}

unsupported! {
    fact = unhandled::WithheldOnInvestments,
    years = 2023..,
    applies_if = found::WithheldOnInvestments,
    otherwise = false,
    effect = MayOverpay,
    reason = "We can't yet count state tax withheld from interest or dividends.",
}

unsupported! {
    fact = unhandled::UnclearAge,
    years = 2023..,
    applies_if = found::UnclearAge,
    otherwise = false,
    effect = MayOverpay,
    reason = "The instructions don't say whether someone whose 65th birthday is on the January 1 after the year gets the exemption for being 65.",
}

unsupported! {
    fact = unhandled::YoungFiler,
    years = 2023..,
    applies_if = found::YoungFiler,
    otherwise = false,
    effect = Unclear,
    reason = "We can't yet handle someone who was under 18 for any of the year, because the rules for health insurance are different.",
}

unsupported! {
    fact = unhandled::NotInsuredAllYear,
    years = 2023..,
    applies_if = found::NotInsuredAllYear,
    otherwise = false,
    effect = MayUnderpay,
    reason = "There can be a penalty for having no health insurance that meets the state's standard for some of the year, and we can't work it out yet.",
}

unsupported! {
    fact = unhandled::MixedInsurance,
    years = 2023..,
    applies_if = found::MixedInsurance,
    otherwise = false,
    effect = Unclear,
    reason = "Schedule HC needs every kind of health insurance that someone had, and we can only show one kind yet.",
}

unsupported! {
    fact = unhandled::OverpaidFamilyLeave,
    years = 2023..,
    applies_if = found::OverpaidFamilyLeave,
    otherwise = false,
    effect = MayOverpay,
    reason = "Your employers together withheld more than one person has to pay for family and medical leave, and we can't work out the credit yet.",
}

unsupported! {
    fact = unhandled::GaveOtherThings,
    years = 2023..,
    applies_if = found::GaveOtherThings,
    otherwise = false,
    effect = MayOverpay,
    reason = "We can't yet deduct things given to charity other than used clothing and household goods, which Massachusetts doesn't count.",
}

unsupported! {
    fact = unhandled::ItemizingMightHelp,
    years = 2023..,
    applies_if = found::ItemizingMightHelp,
    otherwise = false,
    effect = MayOverpay,
    reason = "Massachusetts takes off your medical costs only if you itemize on your federal return. Your standard deduction there is larger, but itemizing anyway could save you more Massachusetts tax than it adds in federal tax. We can't prepare the returns that way yet.",
}

unsupported! {
    fact = unhandled::Surtax,
    years = 2023..,
    applies_if = found::Surtax,
    otherwise = false,
    effect = MayUnderpay,
    reason = "We can't work out the 4% surtax on high incomes yet.",
}

unsupported! {
    fact = unhandled::SeniorCredit,
    years = 2023..,
    applies_if = found::SeniorCredit,
    otherwise = false,
    effect = MayOverpay,
    reason = "You may get the Senior Circuit Breaker Credit for your housing costs, and we can't work it out yet.",
}

unsupported! {
    fact = unhandled::OtherDeductions,
    years = 2023..,
    applies_if = facts::massachusetts::HasOtherDeductions,
    otherwise = false,
    effect = MayOverpay,
    reason = "We can't work out other Massachusetts deductions yet.",
}

unsupported! {
    fact = unhandled::OtherCredits,
    years = 2023..,
    applies_if = facts::massachusetts::HasOtherCredits,
    otherwise = false,
    effect = MayOverpay,
    reason = "We can't work out other Massachusetts credits yet.",
}

unsupported! {
    fact = unhandled::UseTax,
    years = 2023..,
    applies_if = facts::massachusetts::OwesUseTax,
    otherwise = false,
    effect = MayUnderpay,
    reason = "We can't work out sales and use tax yet.",
}

unsupported! {
    fact = unhandled::EarnedIncomeCredit,
    years = 2023..,
    applies_if = us::found::LowEarnedIncome,
    otherwise = false,
    effect = MayOverpay,
    reason = "We can't work out the Massachusetts earned income credit yet.",
}

pub const RULES: &[Rule] = &[
    NOT_RESIDENT_ALL_YEAR,
    OTHER_STATE,
    UNCLEAR_WAGES,
    UNCLEAR_RETIREMENT,
    TAX_EXEMPT_INTEREST,
    BOND_FUND_DIVIDENDS,
    WITHHELD_ON_INVESTMENTS,
    UNCLEAR_AGE,
    YOUNG_FILER,
    NOT_INSURED_ALL_YEAR,
    MIXED_INSURANCE,
    OVERPAID_FAMILY_LEAVE,
    GAVE_OTHER_THINGS,
    ITEMIZING_MIGHT_HELP,
    SURTAX,
    SENIOR_CREDIT,
    OTHER_DEDUCTIONS,
    OTHER_CREDITS,
    USE_TAX,
    EARNED_INCOME_CREDIT,
];
