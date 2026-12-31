//! Numbers that can change every year. The sources are in `params/ma`.

use crate::engine::params;

params! {
    ma, from = "params/ma", years = 2023..=2025 {
        /// The personal exemption for a single filer.
        personal_exemption_single: Money,
        /// The personal exemption for a couple filing jointly.
        personal_exemption_joint: Money,
        /// The exemption for each person who is 65 or older.
        senior_exemption: Money,
        /// People born before this year get it.
        born_before_for_65: u32,
        /// The exemption for each person who is blind.
        blind_exemption: Money,
        /// People born before this year were adults for all of the tax year.
        born_before_for_adults: u32,
        /// Interest from Massachusetts banks that isn't taxed, for a single filer.
        bank_interest_exemption_single: Money in 2023..=2023,
        /// Interest from Massachusetts banks that isn't taxed, for a couple filing jointly.
        bank_interest_exemption_joint: Money in 2023..=2023,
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
        /// A single filer with no more Massachusetts AGI than this owes no tax.
        no_tax_limit_single: Money,
        /// A couple with no more Massachusetts AGI than this owes no tax.
        no_tax_limit_joint: Money,
        /// The most Massachusetts AGI for the limited income credit, for a single filer.
        limited_credit_limit_single: Money,
        /// The most Massachusetts AGI for the limited income credit, for a couple.
        limited_credit_limit_joint: Money,
        /// The limited income credit leaves this share of income over the no-tax limit as tax.
        limited_credit_rate: Rate,
        /// The most that one person pays for family and medical leave.
        family_leave_limit: Money,
        /// The part of the federal earned income credit that the state adds.
        earned_income_credit_rate: Rate,
    }
}
