//! Federal rules, one file per topic. Can't read a state.
//!
//! So far this covers a single filer, or a couple filing jointly, with W-2 wages, interest,
//! dividends and simple retirement payments who take the standard deduction. `detect` notices everything else, and `gaps` stops the return for it.

mod deductions;
mod detect;
mod gaps;
mod high_income;
mod income;
mod itemized;
mod numbers;
mod payments;
pub mod retirement;
mod tax;

use crate::engine::{Date, Module, Money, Person, Return, facts};

facts! {
    us, scope = Return {
        /// Wages from every W-2.
        wages: Money,
        /// Taxable interest.
        taxable_interest: Money,
        /// Ordinary dividends, including the qualified ones.
        ordinary_dividends: Money,
        /// The part of the dividends that is taxed at lower rates.
        qualified_dividends: Money,
        /// Capital gains that funds passed on.
        capital_gain_distributions: Money,
        /// Taxable payments from IRAs.
        ira_distributions: Money,
        /// Taxable payments from pensions, annuities and retirement plans at work.
        pensions: Money,
        /// Everything that is taxed at the lower rates for dividends and capital gains.
        lower_rate_income: Money,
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
        /// State and local income tax paid during the year, whichever year it was for.
        state_income_tax_paid: Money,
        /// Property tax paid on homes.
        property_tax_paid: Money,
        /// How much of the state and local taxes can be itemized.
        state_tax_deduction: Money,
        /// Mortgage interest that can be itemized.
        mortgage_interest: Money,
        /// Gifts to charity that can be itemized.
        charitable_gifts: Money,
        /// Medical costs paid.
        medical_expenses: Money,
        /// How much of them can be itemized.
        medical_deduction: Money,
        /// Everything that can be itemized.
        itemized_deductions: Money,
        /// Whether itemizing gives a larger deduction than the standard one.
        itemizes: bool,
        /// The larger of the itemized and standard deductions.
        deduction: Money,
        /// The deduction for each person who is 65 or older, which started in 2025.
        senior_deduction: Money,
        /// The deductions for tips, overtime and car loan interest.
        temporary_deductions: Money,
        /// Taxable income before the deduction for business income.
        income_before_business_deduction: Money,
        /// The deduction for business income, so far only from REIT dividends.
        business_deduction: Money,
        /// Taxable income.
        taxable_income: Money,
        /// Income tax, before credits.
        income_tax: Money,
        /// Credits that can only reduce the tax to zero.
        nonrefundable_credits: Money,
        /// The credit for foreign tax on dividends.
        foreign_tax_credit: Money,
        /// Income that counts for alternative minimum tax.
        minimum_tax_income: Money,
        /// Alternative minimum tax.
        alternative_minimum_tax: Money,
        /// The extra Medicare tax on high wages.
        additional_medicare_tax: Money,
        /// The part of the itemized state income tax that is for investment income.
        investment_tax_deduction: Money,
        /// Net investment income.
        net_investment_income: Money,
        /// The tax on it when AGI is high.
        net_investment_income_tax: Money,
        /// The extra tax on early withdrawals from retirement plans.
        early_withdrawal_tax: Money,
        /// Any other taxes.
        other_taxes: Money,
        /// Total tax.
        total_tax: Money,
        /// Federal tax withheld on every W-2.
        withheld_from_wages: Money,
        /// Federal tax withheld on every 1099.
        withheld_on_1099s: Money,
        /// The extra Medicare tax that employers withheld.
        additional_medicare_withheld: Money,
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
    us.person, scope = Person {
        /// Whether they count as 65 or older at the end of the year.
        is_65: bool,
        /// Whether they get the deduction for people who are 65 or older.
        gets_senior_deduction: bool,
        /// Their wages that count for Medicare tax, from every job.
        medicare_wages: Money,
        /// Whether they took money out of an IRA of which some was already taxed.
        took_already_taxed_ira_money: bool,
        /// Whether they put more into retirement plans at work than the limit.
        over_deferral_limit: bool,
        /// Whether more Social Security tax was withheld than anyone owes.
        over_social_security_limit: bool,
    }
}

facts! {
    us.found, scope = Return {
        /// Whether the return is anything but one single person's, or a couple's joint return.
        other_status: bool,
        /// Whether someone else can claim anyone on the return.
        claimed_by_someone: bool,
        /// Whether anyone on the return was a nonresident alien at any time.
        nonresident: bool,
        /// Whether anyone may owe self-employment tax on pay from an employer.
        self_employment_tax: bool,
        /// Whether a W-2 has a box we can't handle.
        special_w2_box: bool,
        /// Whether a W-2 has a box 12 code we can't handle.
        special_w2_code: bool,
        /// Whether a W-2 has a box 14 amount that nobody could explain.
        unexplained_w2_amount: bool,
        /// Whether anyone put more into retirement plans at work than the limit.
        excess_deferrals: bool,
        /// Whether interest has an amount we can't handle.
        special_interest: bool,
        /// Whether a 1099-DIV has an amount we can't handle.
        special_dividends: bool,
        /// Whether some dividends are on shares that weren't held for long enough.
        briefly_held_dividends: bool,
        /// Whether some mortgage interest may not count.
        limited_mortgage: bool,
        /// Whether gifts to charity need more forms.
        large_gifts: bool,
        /// Whether itemizing less than the standard deduction could be better.
        itemizing_might_help: bool,
        /// Whether there is something to deduct that we can't handle.
        other_deductions: bool,
        /// Whether a 1099-R has something we can't handle.
        special_retirement: bool,
        /// Whether anyone took money out of an IRA of which some was already taxed.
        taxed_ira_money: bool,
        /// Whether an exception to the tax on early withdrawals might apply.
        early_withdrawal_exception: bool,
        /// Whether the credit for foreign tax needs another form.
        foreign_tax_needs_form: bool,
        /// Whether the tax on a child's investment income might apply.
        child_with_investment_income: bool,
        /// Whether the earned income credit might apply.
        low_earned_income: bool,
        /// Whether too much Social Security tax may have been withheld from anyone.
        excess_social_security: bool,
    }
}

facts! {
    // Each is always false. When it can't be, the return stops.
    us.unhandled, scope = Return {
        /// A filing status that we can't handle.
        other_status: bool,
        /// Dependents.
        dependents: bool,
        /// Someone whom another person can claim.
        claimed_by_someone: bool,
        /// Someone who died during the year.
        someone_died: bool,
        /// Someone who was a nonresident alien.
        nonresident: bool,
        /// A mortgage whose interest can't all be deducted.
        limited_mortgage: bool,
        /// Gifts to charity that need more forms.
        large_gifts: bool,
        /// A return where itemizing less than the standard deduction could be better.
        itemizing_might_help: bool,
        /// Something to deduct that we can't handle.
        other_deductions: bool,
        /// Self-employment tax on pay from an employer.
        self_employment_tax: bool,
        /// Alternative minimum tax on incentive stock options.
        incentive_stock: bool,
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
        /// Dividends with special treatment.
        special_dividends: bool,
        /// Dividends on shares that weren't held for long enough.
        briefly_held_dividends: bool,
        /// A payment from a retirement plan with special treatment.
        special_retirement: bool,
        /// Money from an IRA of which some was already taxed.
        taxed_ira_money: bool,
        /// An exception to the tax on early withdrawals.
        early_withdrawal_exception: bool,
        /// Foreign tax that needs another form.
        foreign_tax: bool,
        /// A loss that lowers the deduction for REIT dividends.
        partnership_loss: bool,
        /// A foreign account or trust.
        foreign_accounts: bool,
        /// The tax on a child's investment income.
        child_with_investment_income: bool,
        /// Health insurance from a Marketplace.
        marketplace_insurance: bool,
        /// The earned income credit.
        earned_income_credit: bool,
        /// The credit for too much Social Security tax.
        excess_social_security: bool,
    }
}

pub const MODULE: Module = Module {
    facts: &[FACTS, person::FACTS, found::FACTS, unhandled::FACTS],
    rules: &[
        income::RULES,
        itemized::RULES,
        deductions::RULES,
        tax::RULES,
        high_income::RULES,
        payments::RULES,
        retirement::RULES,
        detect::RULES,
        gaps::RULES,
    ],
    params: &[numbers::PARAMS],
    outcomes: &[
        detect::W2_CODE_OUTCOMES,
        detect::BOX14_KIND_OUTCOMES,
        retirement::RETIREMENT_CODE_OUTCOMES,
        itemized::DEDUCTION_KIND_OUTCOMES,
    ],
    ..Module::EMPTY
};

/// Whether someone was born before January 2 of a year. Tax law counts a birthday on January 1
/// as if it were the day before.
fn born_before_january_2(born: Date, year: u32) -> bool {
    (u32::from(born.year()), born.month(), born.day()) < (year, 1, 2)
}

#[cfg(test)]
pub mod tests;
