//! Federal law that we don't handle yet, and what detects it.

use super::{
    Adjustments, NonrefundableCredits, OtherIncome, OtherPayments, OtherTaxes, RefundableCredits,
    TemporaryDeductions, found, unhandled,
};
use crate::engine::{Money, Rule, unsupported};
use crate::facts;

unsupported! {
    fact = OtherIncome,
    years = 2023..,
    applies_if = facts::HasOtherIncome,
    otherwise = Money::ZERO,
    effect = MayUnderpay,
    reason = "We only handle W-2 wages and interest so far.",
}

unsupported! {
    fact = Adjustments,
    years = 2023..,
    applies_if = facts::HasAdjustments,
    otherwise = Money::ZERO,
    effect = MayOverpay,
    reason = "We can't work out adjustments to income yet.",
}

unsupported! {
    fact = TemporaryDeductions,
    years = 2025..,
    applies_if = facts::HasTipsOvertimeOrCarLoan,
    otherwise = Money::ZERO,
    effect = MayOverpay,
    reason = "We can't work out the deductions for tips, overtime or car loan interest yet.",
}

unsupported! {
    fact = NonrefundableCredits,
    years = 2023..,
    applies_if = facts::HasOtherCredits,
    otherwise = Money::ZERO,
    effect = MayOverpay,
    reason = "We can't work out tax credits yet.",
}

unsupported! {
    fact = OtherTaxes,
    years = 2023..,
    applies_if = facts::OwesOtherTaxes,
    otherwise = Money::ZERO,
    effect = MayUnderpay,
    reason = "We only handle income tax so far.",
}

// Every refundable credit we know of is either asked about or detected below.
unsupported! {
    fact = RefundableCredits,
    years = 2023..,
    applies_if = facts::HasOtherCredits,
    otherwise = Money::ZERO,
    effect = MayOverpay,
    reason = "We can't work out tax credits yet.",
}

unsupported! {
    fact = OtherPayments,
    years = 2023..,
    applies_if = facts::MadeOtherPayments,
    otherwise = Money::ZERO,
    effect = MayOverpay,
    reason = "We only count tax that was withheld so far.",
}

unsupported! {
    fact = unhandled::OtherStatus,
    years = 2023..,
    applies_if = found::OtherStatus,
    otherwise = false,
    effect = Unclear,
    reason = "We only handle single filers so far.",
}

unsupported! {
    fact = unhandled::Dependents,
    years = 2023..,
    applies_if = facts::HasDependents,
    otherwise = false,
    effect = MayOverpay,
    reason = "We can't handle dependents yet.",
}

unsupported! {
    fact = unhandled::ClaimedBySomeone,
    years = 2023..,
    applies_if = found::ClaimedBySomeone,
    otherwise = false,
    effect = MayUnderpay,
    reason = "We can't yet handle someone who can be claimed as a dependent. Their standard deduction may be smaller.",
}

unsupported! {
    fact = unhandled::OlderOrBlind,
    years = 2023..,
    applies_if = found::OlderOrBlind,
    otherwise = false,
    effect = MayOverpay,
    reason = "We can't yet work out the larger deductions for people who are 65 or older, or blind.",
}

unsupported! {
    fact = unhandled::Nonresident,
    years = 2023..,
    applies_if = found::Nonresident,
    otherwise = false,
    effect = Unclear,
    reason = "We only handle people who were US residents all year.",
}

unsupported! {
    fact = unhandled::SelfEmploymentTax,
    years = 2023..,
    applies_if = found::SelfEmploymentTax,
    otherwise = false,
    effect = MayUnderpay,
    reason = "We can't work out self-employment tax yet. It can be due on pay from a church, a foreign government or an international organization.",
}

unsupported! {
    fact = unhandled::AlternativeMinimumTax,
    years = 2023..,
    applies_if = facts::KeptIncentiveStock,
    otherwise = false,
    effect = MayUnderpay,
    reason = "Keeping shares from incentive stock options can lead to alternative minimum tax, which we can't work out yet.",
}

unsupported! {
    fact = unhandled::VehicleCreditRepayment,
    years = 2023..,
    applies_if = facts::TransferredVehicleCredit,
    otherwise = false,
    effect = MayUnderpay,
    reason = "A vehicle credit that went to the dealer may have to be repaid, which we can't work out yet.",
}

unsupported! {
    fact = unhandled::Itemizing,
    years = 2023..,
    applies_if = facts::Itemizes,
    otherwise = false,
    effect = MayOverpay,
    reason = "We can't work out itemized deductions yet.",
}

unsupported! {
    fact = unhandled::SpecialW2Box,
    years = 2023..,
    applies_if = found::SpecialW2Box,
    otherwise = false,
    effect = Unclear,
    reason = "A W-2 has something in box 8, 10 or 11, or the statutory employee box is checked.",
}

unsupported! {
    fact = unhandled::SpecialW2Code,
    years = 2023..,
    applies_if = found::SpecialW2Code,
    otherwise = false,
    effect = Unclear,
    reason = "A W-2 has a box 12 code that needs another form, or that may mean more income than box 1 shows.",
}

unsupported! {
    fact = unhandled::UnexplainedW2Amount,
    years = 2023..,
    applies_if = found::UnexplainedW2Amount,
    otherwise = false,
    effect = Unclear,
    reason = "We can't tell whether an amount in box 14 of a W-2 matters.",
}

unsupported! {
    fact = unhandled::ExcessDeferrals,
    years = 2023..,
    applies_if = found::ExcessDeferrals,
    otherwise = false,
    effect = MayUnderpay,
    reason = "More may have gone into retirement plans at work than is allowed.",
}

unsupported! {
    fact = unhandled::SpecialInterest,
    years = 2023..,
    applies_if = found::SpecialInterest,
    otherwise = false,
    effect = Unclear,
    reason = "Some interest has a penalty, a premium, a discount, foreign tax or a tax exemption.",
}

unsupported! {
    fact = unhandled::ForeignAccounts,
    years = 2023..,
    applies_if = facts::HasForeignAccounts,
    otherwise = false,
    effect = Unclear,
    reason = "We can't report foreign accounts or trusts yet.",
}

unsupported! {
    fact = unhandled::ChildWithInvestmentIncome,
    years = 2023..,
    applies_if = found::ChildWithInvestmentIncome,
    otherwise = false,
    effect = MayUnderpay,
    reason = "Interest of someone under 24 may be taxed at a parent's rate.",
}

unsupported! {
    fact = unhandled::HighIncome,
    years = 2023..,
    applies_if = found::HighIncome,
    otherwise = false,
    effect = MayUnderpay,
    reason = "We can't yet work out the extra taxes on high incomes.",
}

unsupported! {
    fact = unhandled::MarketplaceInsurance,
    years = 2023..,
    applies_if = facts::HadMarketplaceInsurance,
    otherwise = false,
    effect = Unclear,
    reason = "We can't yet work out the credit for Marketplace health insurance.",
}

unsupported! {
    fact = unhandled::EarnedIncomeCredit,
    years = 2023..,
    applies_if = found::LowEarnedIncome,
    otherwise = false,
    effect = MayOverpay,
    reason = "We can't work out the earned income credit yet.",
}

unsupported! {
    fact = unhandled::ExcessSocialSecurity,
    years = 2023..,
    applies_if = found::ExcessSocialSecurity,
    otherwise = false,
    effect = MayOverpay,
    reason = "Too much Social Security tax may have been withheld.",
}

pub const RULES: &[Rule] = &[
    OTHER_INCOME,
    ADJUSTMENTS,
    TEMPORARY_DEDUCTIONS,
    NONREFUNDABLE_CREDITS,
    OTHER_TAXES,
    REFUNDABLE_CREDITS,
    OTHER_PAYMENTS,
    OTHER_STATUS,
    DEPENDENTS,
    CLAIMED_BY_SOMEONE,
    OLDER_OR_BLIND,
    NONRESIDENT,
    SELF_EMPLOYMENT_TAX,
    ALTERNATIVE_MINIMUM_TAX,
    VEHICLE_CREDIT_REPAYMENT,
    ITEMIZING,
    SPECIAL_W2_BOX,
    SPECIAL_W2_CODE,
    UNEXPLAINED_W2_AMOUNT,
    EXCESS_DEFERRALS,
    SPECIAL_INTEREST,
    FOREIGN_ACCOUNTS,
    CHILD_WITH_INVESTMENT_INCOME,
    HIGH_INCOME,
    MARKETPLACE_INSURANCE,
    EARNED_INCOME_CREDIT,
    EXCESS_SOCIAL_SECURITY,
];
