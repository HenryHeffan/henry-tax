//! Federal law that we don't handle yet, and what detects it.

use super::{
    Adjustments, NonrefundableCredits, OtherIncome, OtherTaxes, RefundableCredits, found, unhandled,
};
use crate::engine::{Money, Rule, unsupported};
use crate::facts;

unsupported! {
    fact = OtherIncome,
    years = 2023..,
    applies_if = facts::HasOtherIncome,
    otherwise = Money::ZERO,
    effect = Unclear,
    reason = "We only handle W-2 wages, interest, dividends, simple retirement payments, Social Security, unemployment and small businesses so far.",
}

unsupported! {
    fact = unhandled::DigitalAssets,
    years = 2023..,
    applies_if = facts::HadDigitalAssets,
    otherwise = false,
    effect = MayUnderpay,
    reason = "We can't work out the tax yet when you got, sold, traded or gave away a digital asset, such as crypto.",
}

unsupported! {
    fact = unhandled::PaymentsUnderAnotherName,
    years = 2023..,
    applies_if = facts::PaidUnderAnotherName,
    otherwise = false,
    effect = Unclear,
    reason = "The IRS needs a former spouse's Social Security number, or a statement about your former name, to find these payments. We can't add that to your return yet.",
}

unsupported! {
    fact = Adjustments,
    years = 2023..,
    applies_if = facts::HasAdjustments,
    otherwise = Money::ZERO,
    effect = MayOverpay,
    reason = "The only adjustments to income we can work out so far are IRA and HSA contributions, student loan interest and the penalty for taking savings out early.",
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
    fact = unhandled::OtherStatus,
    years = 2023..,
    applies_if = found::OtherStatus,
    otherwise = false,
    effect = Unclear,
    reason = "So far we handle single filers, couples who file jointly, and heads of household who were unmarried, list a child or relative who lived with them and paid more than half the cost of their home, or did that for a parent who lived somewhere else. If you were unmarried and paid half or less, choose Single instead. Others can be heads of household too, such as some married people who lived apart, and someone whose spouse died in the last two years may have a better status, but we can't handle those yet.",
}

unsupported! {
    fact = unhandled::Dependents,
    years = 2023..,
    applies_if = found::UnusualDependent,
    otherwise = false,
    effect = Unclear,
    reason = "So far we handle your own children, grandchildren, nieces, nephews, brothers and sisters who lived with you for more than half of the year, who are under 19, students under 24, or disabled, and whom nobody else can claim. We can’t handle one whose parent lived with you too, unless that parent is filing this return with you, or when another relative who lived with you had as much income as you. We also handle parents, grandparents, parents-in-law, and grown children, grandchildren, nieces, nephews, brothers and sisters, if you paid for more than half of their support and they had little income. If your own child lived with you for half of the year or less, we can handle them if they were under 18 and their other parent signed Form 8332 for you. If they were 18 or older, if you have a divorce decree from before 2009 instead, or if something else about them was unusual, you may still be able to claim them, but we can’t work that out yet, so leave them on the list. If your child died this year, you can usually still claim them, but we can’t work it out yet if they would have had certain birthdays later in the year, or if they had no Social Security number. Leave them on the list too. Someone else who doesn't pass these tests may not be a dependent, so take them off the list if that is right. If you signed Form 8332 so that the other parent can claim your child, we can handle that too if the child is under 18 and nothing else is unusual. Otherwise leave them on the list, because you may still get other credits that we can’t handle yet. Something about a child or another person you told us about doesn't fit that, so the return could be wrong.",
}

unsupported! {
    fact = unhandled::SingleWithChildren,
    years = 2023..,
    applies_if = found::SingleWithChildren,
    otherwise = false,
    effect = Unclear,
    reason = "You can probably file as a head of household, which lowers your tax. Choose it as your filing status to go on. If your spouse died in the last two years you may have a better status, which we can't handle yet.",
}

unsupported! {
    fact = unhandled::LateNumber,
    years = 2023..,
    applies_if = facts::HadLateNumber,
    otherwise = false,
    effect = Unclear,
    reason = "Nobody can claim a credit for a child if a parent on the return got their number after it was due. We can't leave the credits out yet.",
}

unsupported! {
    fact = unhandled::MonthsAtHome,
    years = 2023..,
    applies_if = found::TooFewMonths,
    otherwise = false,
    effect = MayUnderpay,
    reason = "You said that a child lived with you for more than half of the year, but entered fewer than 6 months. Change whichever is wrong. A child who was there for half of the year or less doesn’t count for these credits, even if nobody else had them for longer.",
}

unsupported! {
    fact = unhandled::ChildCredits,
    years = 2023..,
    applies_if = found::ChildCreditsRefused,
    otherwise = false,
    effect = Unclear,
    reason = "The IRS refused a credit for a child before, so you may need Form 8862 or have to wait before you claim one again.",
}

unsupported! {
    fact = unhandled::ClaimedBySomeone,
    years = 2023..,
    applies_if = found::UnusualClaimedFiler,
    otherwise = false,
    effect = MayUnderpay,
    reason = "When someone else could claim you as a dependent, we can only handle your return if you are single and have no dependents. Usually, someone who can be claimed can’t claim anyone. If you said that a child lived with you, but it was only a brother, sister or other child whom someone else supports, answer no to that question to go on.",
}

unsupported! {
    fact = unhandled::SomeoneDied,
    years = 2023..,
    applies_if = facts::SomeoneDied,
    otherwise = false,
    effect = Unclear,
    reason = "We can't yet prepare a return for someone who died during the year.",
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
    fact = unhandled::IncentiveStock,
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
    fact = unhandled::UnusualUnemployment,
    years = 2023..,
    applies_if = found::UnusualUnemployment,
    otherwise = false,
    effect = Unclear,
    reason = "We can only tax all of box 1 of a 1099-G for ordinary unemployment. We can't handle amounts you paid back, a wrong form, a program you paid into, railroad unemployment, paid family leave or amounts in boxes 5 to 9.",
}

unsupported! {
    fact = unhandled::LimitedStudentLoan,
    years = 2023..,
    applies_if = found::LimitedStudentLoan,
    otherwise = false,
    effect = Unclear,
    reason = "We can only deduct interest on ordinary student loans. Yours may not count, or only part of it may.",
}

unsupported! {
    fact = unhandled::UnusualBenefits,
    years = 2023..,
    applies_if = found::UnusualBenefits,
    otherwise = false,
    effect = MayOverpay,
    reason = "We can only use the usual worksheet for Social Security benefits. It can tax too much when you repaid more than you got, some were for an earlier year or a terrorist attack, or you put money into a traditional IRA while you had a plan at work.",
}

unsupported! {
    fact = unhandled::LimitedMortgage,
    years = 2023..,
    applies_if = found::LimitedMortgage,
    otherwise = false,
    effect = Unclear,
    reason = "Some of your mortgage interest may not be deductible. That happens with large mortgages, mortgages used for something else or shared with someone, refunds of interest, and a 1098 without an amount in box 2.",
}

unsupported! {
    fact = unhandled::LargeGifts,
    years = 2023..,
    applies_if = found::LargeGifts,
    otherwise = false,
    effect = Unclear,
    reason = "Your gifts to charity need more forms, because the things you gave were worth more than $500 or the gifts are more than 30% of your income.",
}

unsupported! {
    fact = unhandled::ItemizingMightHelp,
    years = 2023..,
    applies_if = found::ItemizingMightHelp,
    otherwise = false,
    effect = MayOverpay,
    reason = "Your standard deduction is larger, but itemizing might still give less tax because of the minimum tax or the tax on investment income. We can't compare the two yet.",
}

unsupported! {
    fact = unhandled::OtherDeductions,
    years = 2023..,
    applies_if = found::OtherDeductions,
    otherwise = false,
    effect = MayOverpay,
    reason = "You listed a deduction that we can't handle yet.",
}

unsupported! {
    fact = unhandled::SpecialW2Box,
    years = 2023..,
    applies_if = found::SpecialW2Box,
    otherwise = false,
    effect = Unclear,
    reason = "A W-2 has something in box 8 or 11, or the statutory employee box is checked.",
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
    fact = unhandled::SpecialDividends,
    years = 2023..,
    applies_if = found::SpecialDividends,
    otherwise = false,
    effect = Unclear,
    reason = "A 1099-DIV has something in box 2b, 2c, 2d, 3, 6, 9, 10, 12 or 13, or more in box 1b or 5 than in box 1a.",
}

unsupported! {
    fact = unhandled::BrieflyHeldDividends,
    years = 2023..,
    applies_if = found::BrieflyHeldDividends,
    otherwise = false,
    effect = MayUnderpay,
    reason = "Dividends on shares you didn't hold for long enough are taxed more, and we can't tell which those are.",
}

unsupported! {
    fact = unhandled::SpecialRetirement,
    years = 2023..,
    applies_if = found::SpecialRetirement,
    otherwise = false,
    effect = Unclear,
    reason = "A 1099-R is for something we can't handle yet. We handle codes 1, 2, 7, G and Q, when the taxable amount is clear and the money wasn't moved somewhere else.",
}

unsupported! {
    fact = unhandled::UnusualCare,
    years = 2023..,
    applies_if = found::UnusualCare,
    otherwise = false,
    effect = Unclear,
    reason = "We can only handle the credit for childcare when the care was for children under 13, given and paid for in the same year, while you (and your spouse, if you file jointly) worked. We can't yet handle care for someone older or disabled, a parent who was a student or disabled, someone who won't give you their number, or someone who worked in your home, because you may owe employment taxes for them (Schedule H).",
}

unsupported! {
    fact = unhandled::UnmatchedCare,
    years = 2023..,
    applies_if = found::UnmatchedCare,
    otherwise = false,
    effect = MayUnderpay,
    reason = "Your childcare costs, with anything that an employer's plan paid (box 10 of a W-2), add up to more than the people or businesses that you listed were paid. Add anyone who is missing, or correct the amounts, because Form 2441 must show who was paid, by you or by the plan.",
}

unsupported! {
    fact = unhandled::UnusualCareBenefits,
    years = 2023..,
    applies_if = found::UnusualCareBenefits,
    otherwise = false,
    effect = MayUnderpay,
    reason = "We can only handle childcare benefits from an employer (box 10 of a W-2) when they are all tax-free. They must have paid for the care of a child under 13 on your return, and can't be more than $5,000 in all, what the care cost, or what either spouse earned. We also can't yet handle money that you lost or moved to another year, or care that an employer gave itself. If the benefits did pay for care, check that you said you paid for care, and that every child is on your list.",
}

unsupported! {
    fact = unhandled::UnmatchedCareBenefits,
    years = 2023..,
    applies_if = found::UnmatchedCareBenefits,
    otherwise = false,
    effect = MayUnderpay,
    reason = "What you paid for each child and what your employer's plan paid (box 10 of your W-2) add up to more than the full cost of the care. Take what the plan paid out of each child's costs, or correct the full cost.",
}

unsupported! {
    fact = unhandled::UnusualEducation,
    years = 2023..,
    applies_if = found::UnusualEducation,
    otherwise = false,
    effect = Unclear,
    reason = "We can only handle the credits for college costs (Form 8863) when each student is you, your spouse or your dependent, went to one school in the US that sent a Form 1098-T, and had no costs that were also paid with tax-free money from a 529 account. We also can't handle a scholarship that counts as income, a credit that the IRS refused before, or paying back an earlier one. If you listed someone who isn't on your return, or the same student twice, take the extra one off the list.",
}

unsupported! {
    fact = unhandled::UnclearStudentAge,
    years = 2023..,
    applies_if = found::UnclearStudentAge,
    otherwise = false,
    effect = MayOverpay,
    reason = "You turned 18, 19 or 24 the day after the year ended. The IRS's instructions for the American opportunity credit (Form 8863) don't say if you count as that old already, which decides whether part of it can be refunded.",
}

unsupported! {
    fact = unhandled::UnusualSavingsWithdrawals,
    years = 2023..,
    applies_if = found::UnusualSavingsWithdrawals,
    otherwise = false,
    effect = MayOverpay,
    reason = "You may get the credit for saving for retirement (Form 8880), but one of you took money out of a retirement account in a year when you two didn't file jointly. That lowers the credit differently for each of you, which we can't work out yet.",
}

unsupported! {
    fact = unhandled::UnusualHsa,
    years = 2023..,
    applies_if = found::UnusualHsa,
    otherwise = false,
    effect = Unclear,
    reason = "We can only handle a health savings account (HSA) if nobody else could claim you as a dependent, you had the same high-deductible plan all year and spent everything you took out on medical care. We also can't handle money moved from an IRA, an Archer MSA, anything put back or left over from another year, an inherited HSA, or someone born on January 1 who might just have turned 55.",
}

unsupported! {
    fact = unhandled::ExcessHsa,
    years = 2023..,
    applies_if = found::ExcessHsa,
    otherwise = false,
    effect = MayUnderpay,
    reason = "More went into a health savings account than the yearly limit, counting what went in through your job. The extra can be taxed, unless you take it out in time. We can't handle that yet.",
}

unsupported! {
    fact = unhandled::UnmentionedHsa,
    years = 2023..,
    applies_if = found::UnmentionedHsa,
    otherwise = false,
    effect = Unclear,
    reason = "Code W in box 12 of a W-2 means that money went into a health savings account (HSA) through your job. Tick the question about HSAs, so that we can fill in Form 8889.",
}

unsupported! {
    fact = unhandled::UnusualIra,
    years = 2023..,
    applies_if = found::UnusualIra,
    otherwise = false,
    effect = Unclear,
    reason = "We can't work out the deduction for money put into an IRA when you also got Social Security benefits, when someone filing jointly also put money into a Roth IRA, when a couple's pay is under twice the yearly limit, or for someone born on January 1 who might just have turned 50.",
}

unsupported! {
    fact = unhandled::ExcessIra,
    years = 2023..,
    applies_if = found::ExcessIra,
    otherwise = false,
    effect = MayUnderpay,
    reason = "Someone put more into IRAs than the yearly limit or their pay allows. The extra has a tax on Form 5329, unless they take it out in time. We can't handle that yet.",
}

unsupported! {
    fact = unhandled::NondeductibleIraAndPayment,
    years = 2023..,
    applies_if = found::NondeductibleIraAndPayment,
    otherwise = false,
    effect = MayOverpay,
    reason = "Someone took money out of an IRA and also put in some that they can't deduct. Form 8606 works out how much of the payment is taxed, and we can't fill it in yet.",
}

unsupported! {
    fact = unhandled::TaxedIraMoney,
    years = 2023..,
    applies_if = found::TaxedIraMoney,
    otherwise = false,
    effect = MayOverpay,
    reason = "Some of the money you took from an IRA may already have been taxed. That needs Form 8606, which we can't fill in yet.",
}

unsupported! {
    fact = unhandled::EarlyWithdrawalException,
    years = 2023..,
    applies_if = found::EarlyWithdrawalException,
    otherwise = false,
    effect = MayOverpay,
    reason = "You may not owe the extra tax on an early withdrawal. That needs Form 5329, which we can't fill in yet.",
}

unsupported! {
    fact = unhandled::ForeignTax,
    years = 2023..,
    applies_if = found::ForeignTaxNeedsForm,
    otherwise = false,
    effect = Unclear,
    reason = "The credit for the foreign tax on your dividends needs Form 1116, which we can't fill in yet.",
}

unsupported! {
    fact = unhandled::PartnershipLoss,
    years = 2023..,
    applies_if = facts::HasPartnershipLoss,
    otherwise = false,
    effect = MayUnderpay,
    reason = "A loss from an earlier year lowers the deduction for REIT dividends, which we can't work out yet.",
}

unsupported! {
    fact = unhandled::UnusualBusiness,
    years = 2023..,
    applies_if = found::UnusualBusiness,
    otherwise = false,
    effect = Unclear,
    reason = "We only handle simple businesses so far: at most five on one return, without goods to sell, employees, equipment that is written off over several years, health insurance or a retirement plan of its own, or losses from earlier years, with a home office for only one of each person’s businesses, and with the standard rate for each mile of one car and the simplified method for a home office. That method is only for a return filed on time, and we only handle an office used all year. You can finish without that deduction by saying that you don't want it. We can't handle a marijuana business, or costs of research or developing software before 2025. We also can't work out what someone with a business can put into an IRA.",
}

unsupported! {
    fact = unhandled::BusinessTips,
    years = 2025..,
    applies_if = found::BusinessTips,
    otherwise = false,
    effect = MayOverpay,
    reason = "We can't work out the deduction for tips that you got in your own business yet.",
}

unsupported! {
    fact = unhandled::BusinessLoss,
    years = 2023..,
    applies_if = found::BusinessLoss,
    otherwise = false,
    effect = MayOverpay,
    reason = "We can't work out a business loss yet. How much of it counts depends on rules that need more forms.",
}

unsupported! {
    fact = unhandled::BusinessOverLimit,
    years = 2023..,
    applies_if = found::BusinessOverLimit,
    otherwise = false,
    effect = MayOverpay,
    reason = "Your income is over the limit for the simple way to work out the deduction for business income. We can't fill in the longer form yet.",
}

unsupported! {
    fact = unhandled::UnclearSelfEmployment,
    years = 2023..,
    applies_if = found::UnclearSelfEmployment,
    otherwise = false,
    effect = Unclear,
    reason = "The IRS taxes a business from $400 of net earnings. Yours are a few cents less, but $400 in whole dollars, and the instructions don't say which counts.",
}

unsupported! {
    fact = unhandled::UnusualSales,
    years = 2023..,
    applies_if = found::UnusualSales,
    otherwise = false,
    effect = Unclear,
    reason = "Some of your sales need Form 8949 or more, such as wash sales, employee stock or a cost that the broker didn't report, and we can't fill that in yet. We also can't handle state tax withheld by a broker, or opportunity funds. If you have losses from an earlier year, check that you entered them without a minus sign.",
}

unsupported! {
    fact = unhandled::ForeignTrust,
    years = 2023..,
    applies_if = facts::HasForeignTrust,
    otherwise = false,
    effect = Unclear,
    reason = "We can't handle foreign trusts yet. You may also have to file Form 3520, apart from your return.",
}

unsupported! {
    fact = unhandled::ForeignFundOrCompany,
    years = 2023..,
    applies_if = facts::HasForeignFundOrCompany,
    otherwise = false,
    effect = Unclear,
    reason = "A foreign fund or company can need Form 8621, 5471 or 8865, which we can't fill in yet, and what a foreign fund pays can be taxed differently.",
}

unsupported! {
    fact = unhandled::LargeForeignAssets,
    years = 2023..,
    applies_if = found::LargeForeignAssets,
    otherwise = false,
    effect = Unclear,
    reason = "With this much in other countries, your return needs Form 8938, which we can't fill in yet.",
}

unsupported! {
    fact = unhandled::ChildWithInvestmentIncome,
    years = 2023..,
    applies_if = found::ChildWithInvestmentIncome,
    otherwise = false,
    effect = MayUnderpay,
    reason = "Investment income of someone under 24 may be taxed at a parent's rate.",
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
    applies_if = facts::LostEarnedIncomeCredit,
    otherwise = false,
    effect = MayOverpay,
    reason = "Once the IRS has refused the earned income credit, it may need Form 8862 before you can get it again, or you may have to wait. We can't handle that yet.",
}

unsupported! {
    fact = unhandled::ExcessSocialSecurity,
    years = 2023..,
    applies_if = found::EmployerOverSocialSecurityLimit,
    otherwise = false,
    effect = MayOverpay,
    reason = "One employer withheld more Social Security tax than anyone owes. Ask that employer to correct it, because the return usually can't.",
}

pub const RULES: &[Rule] = &[
    OTHER_INCOME,
    DIGITAL_ASSETS,
    PAYMENTS_UNDER_ANOTHER_NAME,
    ADJUSTMENTS,
    NONREFUNDABLE_CREDITS,
    OTHER_TAXES,
    REFUNDABLE_CREDITS,
    OTHER_STATUS,
    DEPENDENTS,
    SINGLE_WITH_CHILDREN,
    LATE_NUMBER,
    MONTHS_AT_HOME,
    CHILD_CREDITS,
    CLAIMED_BY_SOMEONE,
    SOMEONE_DIED,
    NONRESIDENT,
    SELF_EMPLOYMENT_TAX,
    INCENTIVE_STOCK,
    VEHICLE_CREDIT_REPAYMENT,
    UNUSUAL_UNEMPLOYMENT,
    LIMITED_STUDENT_LOAN,
    UNUSUAL_BENEFITS,
    LIMITED_MORTGAGE,
    LARGE_GIFTS,
    ITEMIZING_MIGHT_HELP,
    OTHER_DEDUCTIONS,
    SPECIAL_W2_BOX,
    SPECIAL_W2_CODE,
    UNEXPLAINED_W2_AMOUNT,
    EXCESS_DEFERRALS,
    SPECIAL_INTEREST,
    SPECIAL_DIVIDENDS,
    BRIEFLY_HELD_DIVIDENDS,
    SPECIAL_RETIREMENT,
    UNUSUAL_CARE,
    UNMATCHED_CARE,
    UNUSUAL_CARE_BENEFITS,
    UNMATCHED_CARE_BENEFITS,
    UNUSUAL_SAVINGS_WITHDRAWALS,
    UNUSUAL_EDUCATION,
    UNCLEAR_STUDENT_AGE,
    UNUSUAL_HSA,
    EXCESS_HSA,
    UNMENTIONED_HSA,
    UNUSUAL_IRA,
    EXCESS_IRA,
    NONDEDUCTIBLE_IRA_AND_PAYMENT,
    TAXED_IRA_MONEY,
    EARLY_WITHDRAWAL_EXCEPTION,
    FOREIGN_TAX,
    PARTNERSHIP_LOSS,
    UNUSUAL_BUSINESS,
    BUSINESS_TIPS,
    BUSINESS_LOSS,
    BUSINESS_OVER_LIMIT,
    UNCLEAR_SELF_EMPLOYMENT,
    UNUSUAL_SALES,
    FOREIGN_TRUST,
    FOREIGN_FUND_OR_COMPANY,
    LARGE_FOREIGN_ASSETS,
    CHILD_WITH_INVESTMENT_INCOME,
    MARKETPLACE_INSURANCE,
    EARNED_INCOME_CREDIT,
    EXCESS_SOCIAL_SECURITY,
];
