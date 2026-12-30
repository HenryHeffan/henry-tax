//! Numbers that change every year. The sources are in `params/ny`.

use crate::engine::params;
use crate::facts::FilingStatus;

params! {
    ny, from = "params/ny", years = 2023..=2025 {
        /// The standard deduction for someone who can't be claimed as a dependent.
        basic_standard_deduction: Money by FilingStatus,
        /// The state's printed rate schedule.
        tax_rates: Schedule by FilingStatus,
        /// What the printed state tax table was made from, which isn't quite the schedule.
        tax_table_rates: Schedule by FilingStatus,
        /// Below this taxable income, the printed state and city tax tables must be used.
        tax_table_limit: Money,
        /// When New York AGI is over this, the tax computation worksheets apply.
        recapture_threshold: Money,
        /// How much income the benefit of the lower rates is taken back over.
        recapture_phase_in: Money,
        /// The most taxable income for the first worksheet.
        recapture_first_limit: Money by FilingStatus,
        /// The rate that the first worksheet works up to.
        recapture_first_rate: Rate by FilingStatus,
        /// The New York AGI where each worksheet starts, by taxable income.
        recapture_start: Schedule by FilingStatus,
        /// The printed Recapture Base amount, by taxable income.
        recapture_base: Schedule by FilingStatus,
        /// The printed Incremental Benefit amount, by taxable income.
        recapture_benefit: Schedule by FilingStatus,
        /// When New York AGI is over this, the top rate applies to all taxable income.
        top_rate_threshold: Money,
        /// The top rate.
        top_rate: Rate,
        /// The household credit for a single filer, by federal AGI.
        household_credit_single: Schedule,
        /// The household credit for a couple with no dependents, by federal AGI.
        household_credit_joint: Schedule,
        /// The city's printed rate schedule.
        city_tax_rates: Schedule by FilingStatus,
        /// The city household credit for a single filer, by federal AGI.
        city_household_credit_single: Schedule,
        /// The city household credit for a couple with no dependents, by federal AGI.
        city_household_credit_joint: Schedule,
        /// The fixed amount of the city school tax credit.
        city_school_credit: Money by FilingStatus,
        /// The most income for the fixed amount of the school tax credit.
        city_school_credit_income_limit: Money,
        /// The rate reduction amount of the school tax credit, by city taxable income.
        city_school_credit_rates: Schedule by FilingStatus,
        /// The most income for the rate reduction amount of the school tax credit.
        city_school_credit_rates_income_limit: Money,
        /// The most retirement income that each person can leave out.
        pension_exclusion_limit: Money,
        /// People born by June 30 of this year were 59½ before the tax year started.
        pension_exclusion_birth_year: u32,
    }
}
