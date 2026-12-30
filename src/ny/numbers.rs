//! Numbers that change every year. The sources are in `params/ny`.

use crate::engine::params;
use crate::facts::FilingStatus;

params! {
    ny, from = "params/ny", years = 2023..=2025 {
        /// The standard deduction for someone who can't be claimed as a dependent.
        basic_standard_deduction: Money by FilingStatus,
        /// The state's printed rate schedule.
        tax_rates: Schedule by FilingStatus,
        /// Below this taxable income, the printed state and city tax tables must be used.
        tax_table_limit: Money,
        /// When New York AGI is over this, the tax computation worksheets apply.
        recapture_threshold: Money,
        /// The household credit for a single filer, by federal AGI.
        household_credit_single: Schedule,
        /// The city's printed rate schedule.
        city_tax_rates: Schedule by FilingStatus,
        /// The city household credit for a single filer, by federal AGI.
        city_household_credit_single: Schedule,
        /// The fixed amount of the city school tax credit.
        city_school_credit: Money by FilingStatus,
        /// The most income for the fixed amount of the school tax credit.
        city_school_credit_income_limit: Money,
        /// The rate reduction amount of the school tax credit, by city taxable income.
        city_school_credit_rates: Schedule by FilingStatus,
        /// The most income for the rate reduction amount of the school tax credit.
        city_school_credit_rates_income_limit: Money,
    }
}
