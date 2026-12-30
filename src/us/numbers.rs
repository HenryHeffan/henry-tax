//! Numbers that change every year. The sources are in `params/us`.

use crate::engine::params;
use crate::facts::FilingStatus;

params! {
    us, from = "params/us", years = 2023..=2025 {
        /// The standard deduction for someone under 65, not blind and not a dependent.
        basic_standard_deduction: Money by FilingStatus,
        /// The rate on each slice of taxable income.
        tax_rates: Brackets by FilingStatus,
        /// Below this taxable income, the printed tax table must be used.
        tax_table_limit: Money,
        /// People born before January 2 of this year are 65 or older.
        born_before_for_65: u32,
        /// People born after January 1 of this year are under 24.
        born_after_for_under_24: u32,
        /// The investment income a child can have before it is taxed at a parent's rate.
        child_investment_income_limit: Money,
        /// People born before January 2 of this year are at least 25.
        born_before_for_25: u32,
        /// AGI must be under this to get the earned income credit without a child.
        earned_income_credit_limit: Money,
        /// The most Social Security tax that anyone owes on wages.
        social_security_tax_limit: Money,
        /// The most that someone under 50 can put into most retirement plans at work.
        elective_deferral_limit: Money,
        /// The most that someone under 50 can put into a SIMPLE plan.
        simple_deferral_limit: Money,
        /// Medicare wages over this have an extra tax.
        additional_medicare_tax_threshold: Money,
        /// Investment income has an extra tax when AGI is over this.
        net_investment_income_tax_threshold: Money,
    }
}
