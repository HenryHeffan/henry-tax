//! New York and New York City rules. May read federal facts.
//!
//! So far this covers a single person or a couple filing jointly who lived in New York State all
//! year, and either all year or not at all in New York City. `detect` notices everything else, and `gaps` stops the return
//! for it. A federal gap stops this one too when it changes something that New York uses.

mod copies;
mod detect;
mod earned_income;
mod gaps;
mod itemized;
mod local;
mod numbers;
mod paperwork;
mod payments;
mod retirement;
mod state;

use crate::engine::{Module, Money, Person, Return, facts};
use crate::facts::{RetirementForms, W2s, retirement_forms, w2s};

facts! {
    ny, scope = Return {
        /// Federal AGI, and what New York adds to it.
        income_with_additions: Money,
        /// Interest on US government bonds, which New York doesn't tax.
        us_bond_interest: Money,
        /// The part of dividends from funds that comes from US government bonds.
        bond_fund_dividends: Money,
        /// Both of those.
        us_bond_income: Money,
        /// Pensions from the federal government, New York State and local governments in it, which
        /// New York doesn't tax.
        government_pensions: Money,
        /// The part of other retirement income that New York doesn't tax.
        pension_exclusion: Money,
        /// Everything that New York takes off it.
        total_subtractions: Money,
        /// Other changes that New York makes to federal income.
        other_changes: Money,
        /// New York adjusted gross income.
        agi: Money,
        /// The New York standard deduction.
        standard_deduction: Money,
        /// Medical costs up to this don't count.
        medical_floor: Money,
        /// Medical costs that can be itemized.
        medical_deduction: Money,
        /// Union dues.
        union_dues: Money,
        /// Union dues up to this count in another way.
        union_dues_floor: Money,
        /// Union dues above it.
        union_dues_over_floor: Money,
        /// The deductions that are limited for higher federal incomes.
        itemized_with_limit: Money,
        /// How much the limit takes off them.
        itemized_over_limit: Money,
        /// Whether the lowest of the limits might apply, as the form asks.
        may_be_limited: bool,
        /// What is left, with medical costs.
        itemized_after_limit: Money,
        /// The state income tax in it, which New York takes off.
        income_tax_taken_off: Money,
        /// What is left after that.
        itemized_after_income_tax: Money,
        /// The other union dues, which New York adds back.
        union_dues_added_back: Money,
        /// Itemized deductions, before the cuts for higher New York incomes.
        itemized_before_cuts: Money,
        /// The cut for higher New York incomes.
        itemized_cut: Money,
        /// Everything that can be itemized.
        itemized_deductions: Money,
        /// Whether they are more than the standard deduction.
        itemizes: bool,
        /// The larger of the itemized and standard deductions.
        deduction: Money,
        /// Income after the deduction, before any exemption.
        income_after_deduction: Money,
        /// New York taxable income.
        taxable_income: Money,
        /// New York State income tax, before credits.
        income_tax: Money,
        /// The benefit of the lower tax rates that is taken back when New York AGI is over
        /// $107,650. It is part of the income tax.
        recaptured_benefit: Money,
        /// The household credit.
        household_credit: Money,
        /// Credits that can only lower the tax to zero.
        total_credits: Money,
        /// New York State income tax, after credits.
        tax_after_credits: Money,
        /// All New York State tax other than sales and use tax.
        total_state_tax: Money,
        /// All New York City and Yonkers tax.
        total_local_tax: Money,
        /// Sales and use tax.
        use_tax: Money,
        /// All New York State and local tax.
        total_tax: Money,
        /// New York State tax withheld on every W-2.
        state_withheld: Money,
        /// Estimated tax and extension payments, for the state and the city.
        estimated_payments: Money,
        /// The state's part of the federal earned income credit.
        earned_income_credit_before_household_credit: Money,
        /// How much of the household credit has already lowered the tax.
        household_credit_already_used: Money,
        /// The state earned income credit.
        earned_income_credit: Money,
        /// Any other credits that are paid out even when there is no tax, other than the city's.
        refundable_credits: Money,
        /// Total payments.
        total_payments: Money,
        /// The amount overpaid, all of which is refunded.
        refund: Money,
        /// The amount owed, before any penalty for paying late.
        amount_owed: Money,
        /// Whether someone whose home wasn't in the city had living quarters there.
        has_city_living_quarters: bool,
        /// The most days that anyone on the return was in the city. Zero without living quarters there.
        days_in_city: u32,
    }
}

facts! {
    ny.person, scope = Person {
        /// Their retirement income that can be left out up to a limit.
        other_retirement_income: Money,
        /// How much of it is left out.
        pension_exclusion: Money,
        /// Whether they have some, and turned 59½ during the year.
        turned_59_and_a_half: bool,
        /// Whether they have some that New York might leave out.
        unclear_retirement_income: bool,
    }
}

facts! {
    ny.city, scope = Return {
        /// Whether the filer was a New York City resident all year.
        resident: bool,
        /// The income that the city taxes.
        taxable_income: Money,
        /// New York City income tax, before credits.
        income_tax: Money,
        /// The New York City household credit.
        household_credit: Money,
        /// What is left of it after that.
        tax_after_household_credit: Money,
        /// New York City income tax, after credits.
        tax_after_credits: Money,
        /// The fixed amount of the school tax credit.
        school_credit: Money,
        /// The rate reduction amount of the school tax credit.
        school_credit_rate_reduction: Money,
        /// The city earned income credit.
        earned_income_credit: Money,
        /// New York City tax withheld on every W-2.
        withheld: Money,
    }
}

facts! {
    // Which other forms the return has.
    ny.needs, scope = Return {
        /// A copy of every W-2.
        it2: bool,
        /// The claim for the earned income credits.
        it215: bool,
        /// A copy of every 1099-R, if New York tax was withheld.
        it1099r: bool,
    }
}

// New York's copies of these forms take whole dollars, and the forms themselves have cents.
facts! {
    ny.w2, scope = W2s {
        /// Federal wages on a W-2, in whole dollars.
        wages: Money,
    }
}

facts! {
    ny.w2_coded, scope = w2s::Coded {
        /// An amount in box 12, in whole dollars.
        amount: Money,
    }
}

facts! {
    ny.w2_other, scope = w2s::Other {
        /// An amount in box 14, in whole dollars.
        amount: Money,
    }
}

facts! {
    ny.w2_state, scope = w2s::States {
        /// One state's wages, in whole dollars.
        wages: Money,
        /// One state's tax withheld, in whole dollars.
        withheld: Money,
    }
}

facts! {
    ny.w2_locality, scope = w2s::Localities {
        /// One place's wages, in whole dollars.
        wages: Money,
        /// One place's tax withheld, in whole dollars.
        withheld: Money,
    }
}

facts! {
    ny.retirement_form, scope = RetirementForms {
        /// The payment on a 1099-R, in whole dollars.
        gross: Money,
        /// The taxable part, in whole dollars.
        taxable: Money,
        /// What an employee paid in, in whole dollars.
        employee_contributions: Money,
    }
}

facts! {
    ny.retirement_form_state, scope = retirement_forms::States {
        /// One state's part of the payment, in whole dollars.
        distribution: Money,
        /// One state's tax withheld, in whole dollars.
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
        /// Whether more dividends are said to come from bonds than there are.
        bond_dividends_over_total: bool,
        /// Whether we can't tell how much retirement income New York leaves out.
        unclear_pension: bool,
        /// Whether a state or city withheld tax on a 1099 in a way we can't count.
        withheld_on_1099s: bool,
    }
}

facts! {
    // Each is always false. When it can't be, the return stops.
    ny.unhandled, scope = Return {
        /// Dependents.
        dependents: bool,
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
        /// More dividends from bonds than there are dividends.
        bond_fund_dividends: bool,
        /// Retirement income that New York might leave out.
        unclear_pension: bool,
        /// State or city tax withheld on a 1099.
        withheld_on_1099s: bool,
    }
}

pub const MODULE: Module = Module {
    facts: &[
        FACTS,
        person::FACTS,
        city::FACTS,
        needs::FACTS,
        w2::FACTS,
        w2_coded::FACTS,
        w2_other::FACTS,
        w2_state::FACTS,
        w2_locality::FACTS,
        retirement_form::FACTS,
        retirement_form_state::FACTS,
        found::FACTS,
        unhandled::FACTS,
    ],
    rules: &[
        state::RULES,
        itemized::RULES,
        local::RULES,
        earned_income::RULES,
        payments::RULES,
        paperwork::RULES,
        copies::RULES,
        retirement::RULES,
        detect::RULES,
        gaps::RULES,
    ],
    params: &[numbers::PARAMS],
    outcomes: &[
        detect::HOME_STATE_OUTCOMES,
        detect::CITY_RESIDENCE_OUTCOMES,
        detect::STATE_OUTCOMES,
        detect::TAX_PLACE_OUTCOMES,
        retirement::RETIREMENT_SOURCE_OUTCOMES,
    ],
    ..Module::EMPTY
};

#[cfg(test)]
mod tests;
