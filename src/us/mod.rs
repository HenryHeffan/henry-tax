//! Federal rules, one file per topic. Can't read a state.
//!
//! So far this covers a single filer with W-2 wages and interest who takes the standard
//! deduction. `detect` notices everything else, and `gaps` stops the return for it.

mod deductions;
mod detect;
mod gaps;
mod income;
mod numbers;
mod payments;
mod tax;

use crate::engine::{Date, Module, Money, Return, facts};

facts! {
    us, scope = Return {
        /// Wages from every W-2.
        wages: Money,
        /// Taxable interest.
        taxable_interest: Money,
        /// Income from anything else.
        other_income: Money,
        /// Total income.
        total_income: Money,
        /// Adjustments to income.
        adjustments: Money,
        /// Adjusted gross income.
        agi: Money,
        /// The standard deduction.
        standard_deduction: Money,
        /// The deductions for tips, overtime, car loan interest and older people.
        temporary_deductions: Money,
        /// Taxable income.
        taxable_income: Money,
        /// Income tax, before credits.
        income_tax: Money,
        /// Credits that can only reduce the tax to zero.
        nonrefundable_credits: Money,
        /// Taxes other than income tax.
        other_taxes: Money,
        /// Total tax.
        total_tax: Money,
        /// Federal tax withheld on every W-2.
        withheld_from_wages: Money,
        /// Federal tax withheld on every 1099.
        withheld_from_interest: Money,
        /// Estimated tax and other payments made directly.
        other_payments: Money,
        /// Credits that are paid out even when there is no tax.
        refundable_credits: Money,
        /// Total payments.
        total_payments: Money,
        /// The amount overpaid, all of which is refunded.
        refund: Money,
        /// The amount owed, before any penalty for paying late.
        amount_owed: Money,
    }
}

facts! {
    us.found, scope = Return {
        /// Whether the return is anything but one single person's.
        other_status: bool,
        /// Whether someone else can claim the filer.
        claimed_by_someone: bool,
        /// Whether the filer is 65 or older, or blind.
        older_or_blind: bool,
        /// Whether the filer was a nonresident alien at any time.
        nonresident: bool,
        /// Whether the filer may owe self-employment tax on pay from an employer.
        self_employment_tax: bool,
        /// Whether a W-2 has a box we can't handle.
        special_w2_box: bool,
        /// Whether a W-2 has a box 12 code we can't handle.
        special_w2_code: bool,
        /// Whether a W-2 has a box 14 amount that nobody could explain.
        unexplained_w2_amount: bool,
        /// Whether more was put into retirement plans at work than the limit.
        excess_deferrals: bool,
        /// Whether interest has an amount we can't handle.
        special_interest: bool,
        /// Whether the tax on a child's investment income might apply.
        child_with_investment_income: bool,
        /// Whether Additional Medicare Tax or net investment income tax might apply.
        high_income: bool,
        /// Whether the filer might get the earned income credit.
        low_earned_income: bool,
        /// Whether too much Social Security tax may have been withheld.
        excess_social_security: bool,
    }
}

facts! {
    // Each is always false. When it can't be, the return stops.
    us.unhandled, scope = Return {
        /// A filing status other than single.
        other_status: bool,
        /// Dependents.
        dependents: bool,
        /// A filer whom someone else can claim.
        claimed_by_someone: bool,
        /// A filer who is 65 or older, or blind.
        older_or_blind: bool,
        /// A filer who was a nonresident alien.
        nonresident: bool,
        /// Itemized deductions.
        itemizing: bool,
        /// Self-employment tax on pay from an employer.
        self_employment_tax: bool,
        /// Alternative minimum tax on incentive stock options.
        alternative_minimum_tax: bool,
        /// Repaying a vehicle credit.
        vehicle_credit_repayment: bool,
        /// A W-2 box.
        special_w2_box: bool,
        /// A W-2 box 12 code.
        special_w2_code: bool,
        /// A W-2 box 14 amount.
        unexplained_w2_amount: bool,
        /// Too much put into retirement plans.
        excess_deferrals: bool,
        /// Interest with special treatment.
        special_interest: bool,
        /// A foreign account or trust.
        foreign_accounts: bool,
        /// The tax on a child's investment income.
        child_with_investment_income: bool,
        /// Additional Medicare Tax and net investment income tax.
        high_income: bool,
        /// Health insurance from a Marketplace.
        marketplace_insurance: bool,
        /// The earned income credit.
        earned_income_credit: bool,
        /// The credit for too much Social Security tax.
        excess_social_security: bool,
    }
}

pub const MODULE: Module = Module {
    facts: &[FACTS, found::FACTS, unhandled::FACTS],
    rules: &[
        income::RULES,
        deductions::RULES,
        tax::RULES,
        payments::RULES,
        detect::RULES,
        gaps::RULES,
    ],
    params: &[numbers::PARAMS],
    outcomes: &[detect::W2_CODE_OUTCOMES, detect::BOX14_KIND_OUTCOMES],
    ..Module::EMPTY
};

/// Whether someone was born before January 2 of a year. Tax law counts a birthday on January 1
/// as if it were the day before.
fn born_before_january_2(born: Date, year: u32) -> bool {
    (u32::from(born.year()), born.month(), born.day()) < (year, 1, 2)
}

#[cfg(test)]
pub mod tests;
