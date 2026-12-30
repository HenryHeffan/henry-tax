//! New York and New York City rules. May read federal facts.
//!
//! So far this covers a single person or a couple filing jointly who lived in New York State all
//! year, and either all year or not at all in New York City. `detect` notices everything else, and `gaps` stops the return
//! for it. A federal gap stops this one too when it changes something that New York uses.

mod detect;
mod gaps;
mod local;
mod numbers;
mod payments;
mod state;

use crate::engine::{Module, Money, Return, facts};

facts! {
    ny, scope = Return {
        /// Interest on US government bonds, which New York doesn't tax.
        us_bond_interest: Money,
        /// Other changes that New York makes to federal income.
        other_changes: Money,
        /// New York adjusted gross income.
        agi: Money,
        /// The New York standard deduction.
        standard_deduction: Money,
        /// New York taxable income.
        taxable_income: Money,
        /// New York State income tax, before credits.
        income_tax: Money,
        /// The benefit of the lower tax rates that is taken back when New York AGI is over
        /// $107,650. It is part of the income tax.
        recaptured_benefit: Money,
        /// The household credit.
        household_credit: Money,
        /// New York State income tax, after credits.
        tax_after_credits: Money,
        /// Sales and use tax.
        use_tax: Money,
        /// All New York State and local tax.
        total_tax: Money,
        /// New York State tax withheld on every W-2.
        state_withheld: Money,
        /// Credits that are paid out even when there is no tax, other than the city's.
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
    ny.city, scope = Return {
        /// Whether the filer was a New York City resident all year.
        resident: bool,
        /// New York City income tax, before credits.
        income_tax: Money,
        /// The New York City household credit.
        household_credit: Money,
        /// New York City income tax, after credits.
        tax_after_credits: Money,
        /// The fixed amount of the school tax credit.
        school_credit: Money,
        /// The rate reduction amount of the school tax credit.
        school_credit_rate_reduction: Money,
        /// New York City tax withheld on every W-2.
        withheld: Money,
    }
}

facts! {
    ny.found, scope = Return {
        /// Whether anyone lived outside New York State at any time.
        not_resident_all_year: bool,
        /// Whether anyone was a city resident for part of the year.
        part_year_city_resident: bool,
        /// Whether someone who says they weren't a city resident may count as one.
        possible_city_resident: bool,
        /// Whether only one of a couple was a city resident.
        mixed_city_residence: bool,
        /// Whether a Yonkers tax might apply.
        yonkers: bool,
        /// Whether a W-2 is from another state.
        other_state: bool,
        /// Whether a W-2 has an amount that New York adds back to income.
        added_back: bool,
        /// Whether some dividends may come from US government bonds.
        bond_fund_dividends: bool,
        /// Whether a state withheld tax from interest or dividends.
        withheld_on_1099s: bool,
    }
}

facts! {
    // Each is always false. When it can't be, the return stops.
    ny.unhandled, scope = Return {
        /// Someone who wasn't a state resident all year.
        not_resident_all_year: bool,
        /// Someone who was a city resident for part of the year.
        part_year_city_resident: bool,
        /// Someone who may count as a city resident.
        possible_city_resident: bool,
        /// A couple with only one city resident.
        mixed_city_residence: bool,
        /// Yonkers taxes.
        yonkers: bool,
        /// Income from another state.
        other_state: bool,
        /// Amounts that New York adds back to income.
        added_back: bool,
        /// Dividends from US government bonds.
        bond_fund_dividends: bool,
        /// State tax withheld from interest or dividends.
        withheld_on_1099s: bool,
        /// The state and city earned income credits.
        earned_income_credit: bool,
        /// Payments other than withholding.
        other_payments: bool,
    }
}

pub const MODULE: Module = Module {
    facts: &[FACTS, city::FACTS, found::FACTS, unhandled::FACTS],
    rules: &[
        state::RULES,
        local::RULES,
        payments::RULES,
        detect::RULES,
        gaps::RULES,
    ],
    params: &[numbers::PARAMS],
    outcomes: &[detect::STATE_OUTCOMES, detect::TAX_PLACE_OUTCOMES],
    ..Module::EMPTY
};

#[cfg(test)]
mod tests;
