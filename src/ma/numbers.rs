//! Numbers that can change every year. The sources are in `params/ma`.

use crate::engine::params;
use crate::facts::FilingStatus;

params! {
    ma, from = "params/ma", years = 2023..=2025 {
        /// The exemption that everybody gets.
        personal_exemption: Money by FilingStatus,
        /// The exemption for each dependent.
        dependent_exemption: Money,
        /// The exemption for each person who is 65 or older.
        senior_exemption: Money,
        /// People born before this year get it.
        born_before_for_65: u32,
        /// The exemption for each person who is blind.
        blind_exemption: Money,
        /// People born before this year were adults for all of the tax year.
        born_before_for_adults: u32,
        /// Interest from Massachusetts banks that isn't taxed.
        bank_interest_exemption: Money by FilingStatus in 2023..=2023,
        /// The most that each person can deduct for Social Security, Medicare and public pensions.
        retirement_contribution_limit: Money,
        /// How much of the rent can be deducted.
        rent_share: Rate,
        /// The most rent that a return can deduct.
        rent_deduction_limit: Money,
        /// The rate on wages, interest, dividends and long-term capital gains.
        tax_rate: Rate,
        /// Up to this taxable income, the printed tax table must be used.
        tax_table_limit: Money,
        /// The surtax applies to taxable income over this.
        surtax_threshold: Money,
        /// Someone with no more Massachusetts AGI than this owes no tax.
        no_tax_limit: Money by FilingStatus,
        /// What each dependent adds to that.
        no_tax_limit_each: Money,
        /// The most Massachusetts AGI for the limited income credit.
        limited_credit_limit: Money by FilingStatus,
        /// What each dependent adds to that.
        limited_credit_limit_each: Money,
        /// The limited income credit leaves this share of income over the no-tax limit as tax.
        limited_credit_rate: Rate,
        /// The most that one person pays for family and medical leave.
        family_leave_limit: Money,
        /// The part of the federal earned income credit that the state adds.
        earned_income_credit_rate: Rate,
        /// The credit for each dependent who is young, or can't care for themselves.
        family_credit: Money,
        /// Someone born in this year or later was under 13 at the end of the year.
        first_birth_year_under_13: u32,
    }
}
