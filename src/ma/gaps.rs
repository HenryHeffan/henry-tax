//! Massachusetts law that we don't handle yet, and what detects it.

use super::{found, unhandled};
use crate::engine::{Rule, unsupported};
use crate::facts;
use crate::us;

unsupported! {
    fact = unhandled::ManyDependents,
    years = 2023..,
    applies_if = found::ManyDependents,
    otherwise = false,
    effect = MayOverpay,
    reason = "Schedule DI only has room for 10 dependents, and we can't add the statement for more yet.",
}

// The instructions for line 46 list "disabled" beside "incapable of taking care of himself or
// herself", but mass.gov says that they are the same.
unsupported! {
    fact = unhandled::UnclearDisability,
    years = 2023..,
    applies_if = found::UnclearDisability,
    otherwise = false,
    effect = MayOverpay,
    reason = "Massachusetts isn't clear about whether its family credit covers someone disabled who can care for themselves, or a relative of 65 or older who lives somewhere else, so we can't work it out.",
}

unsupported! {
    fact = unhandled::ReleasedChild,
    years = 2023..,
    applies_if = found::ReleasedChild,
    otherwise = false,
    effect = Unclear,
    reason = "Massachusetts isn't clear about which parent gets its family credit for a child whom one parent lets the other claim with Form 8332, so we can't work it out.",
}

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
    reason = "We can only work out the credit for tax paid to another state in simple cases: states that each taxed different pay, which Massachusetts also taxes, and no more of it than box 1 of your W-2s shows. With several states, we also stop if one charged less than the most that its credit can be and another charged more, because the instructions don’t say how to combine them. We can't do it for a 1099 from another state yet.",
}

unsupported! {
    fact = unhandled::UnusualBusiness,
    years = 2023..,
    applies_if = facts::massachusetts::HasUnusualBusiness,
    otherwise = false,
    effect = Unclear,
    reason = "Massachusetts has its own rules for something in this business, and we can't work them out yet.",
}

unsupported! {
    fact = unhandled::Sales,
    years = 2023..,
    applies_if = us::needs::ScheduleD,
    otherwise = false,
    effect = Unclear,
    reason = "Massachusetts taxes sales of investments, and losses from earlier years, by its own rules, which we can't work out yet.",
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
    applies_if = found::BondDividendsOverTotal,
    otherwise = false,
    effect = MayUnderpay,
    reason = "You said that more of your dividends come from bonds than box 1a of your 1099-DIVs shows in all. Check the amount.",
}

unsupported! {
    fact = unhandled::UnclearRent,
    years = 2023..,
    applies_if = found::UnclearRent,
    otherwise = false,
    effect = Unclear,
    reason = "Massachusetts isn't clear about whether rent for a home counts in full when part of the home is an office that you deduct. We stop when that could change your deduction for rent.",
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

// The instructions and the law don't say when someone has to be in the household, but mass.gov says at the end of
// the year.
unsupported! {
    fact = unhandled::DependentDied,
    years = 2023..,
    applies_if = facts::massachusetts::DependentDied,
    otherwise = false,
    effect = Unclear,
    reason = "Massachusetts isn't clear about whether its family credit covers someone who died during the year, so we can't work it out. Your federal return isn't affected.",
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

pub const RULES: &[Rule] = &[
    MANY_DEPENDENTS,
    UNCLEAR_DISABILITY,
    RELEASED_CHILD,
    DEPENDENT_DIED,
    NOT_RESIDENT_ALL_YEAR,
    OTHER_STATE,
    UNUSUAL_BUSINESS,
    SALES,
    UNCLEAR_WAGES,
    UNCLEAR_RETIREMENT,
    TAX_EXEMPT_INTEREST,
    BOND_FUND_DIVIDENDS,
    UNCLEAR_RENT,
    UNCLEAR_AGE,
    YOUNG_FILER,
    NOT_INSURED_ALL_YEAR,
    MIXED_INSURANCE,
    OVERPAID_FAMILY_LEAVE,
    GAVE_OTHER_THINGS,
    SURTAX,
    SENIOR_CREDIT,
    OTHER_DEDUCTIONS,
    OTHER_CREDITS,
    USE_TAX,
];
