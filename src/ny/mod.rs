//! New York and New York City rules. May read federal facts.
//!
//! So far this covers single people, couples filing jointly and heads of household, with their own
//! children, who lived in New York State all year, and either all year or not at all in New York City. `detect` notices everything else, and `gaps` stops the return
//! for it. A federal gap stops this one too when it changes something that New York uses.

mod bonds;
mod care;
mod child_credit;
mod copies;
mod dependents;
mod detect;
mod earned_income;
mod elimination;
mod gaps;
mod itemized;
mod local;
mod numbers;
mod paperwork;
mod payments;
mod resident_credit;
mod retirement;
mod state;

use crate::engine::{Dependent, Module, Money, Person, Rate, Return, facts};
use crate::facts::{OtherStates, RetirementForms, W2s, retirement_forms, w2s};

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
        /// How many dependents are on the return.
        dependents: u32,
        /// The exemption for them.
        dependent_exemption: Money,
        /// How many people are on the return, with the dependents.
        family_size: u32,
        /// New York taxable income.
        taxable_income: Money,
        /// New York State income tax, before credits.
        income_tax: Money,
        /// The benefit of the lower tax rates that is taken back when New York AGI is over
        /// $107,650. It is part of the income tax.
        recaptured_benefit: Money,
        /// The household credit.
        household_credit: Money,
        /// The credit for tax that another state charged.
        resident_credit: Money,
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
        /// Tax after the credit for tax that another state charged, for the earned income credit.
        tax_after_resident_credit: Money,
        /// How much of the household credit has already lowered the tax.
        household_credit_already_used: Money,
        /// The state earned income credit.
        earned_income_credit: Money,
        /// The Empire State child credit.
        child_credit: Money,
        /// Whether the filer can claim everyone whose care they paid for as a dependent.
        all_in_care_are_dependents: bool,
        /// What was paid for childcare, in whole dollars.
        care_costs: Money,
        /// The most costs that count for this many children, less an employer's benefits.
        care_limit_after_benefits: Money,
        /// The part of the costs that is within that limit.
        limited_care_costs: Money,
        /// The part of that which isn't more than either spouse's pay.
        care_costs_that_count: Money,
        /// What the federal credit would be for that.
        care_credit_before_limit: Money,
        /// The share of that which the state gives. It can be more than all of it.
        care_credit_rate: Rate,
        /// The state credit for childcare.
        care_credit: Money,
        /// The state and city credits for childcare.
        care_credits: Money,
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
    ny.dependent, scope = Dependent {
        /// Whether they count for the Empire State child credit.
        counts_for_child_credit: bool,
        /// Whether they count for it and are under 4. Only from 2025.
        is_under_4: bool,
    }
}

facts! {
    ny.child_credit_parts, scope = Return {
        /// How many children count.
        children: u32,
        /// How many of them are under 4. Only from 2025.
        under_4: u32,
        /// How many of them are 4 or older. Only from 2025.
        from_4: u32,
        /// The credit for those under 4.
        for_under_4: Money,
        /// The credit for those who are 4 or older.
        for_from_4: Money,
        /// Both of those.
        before_income: Money,
        /// Federal AGI, rounded down to $1,000.
        income: Money,
        /// How much of it is over the limit.
        income_over_limit: Money,
        /// How much that takes off the credit.
        reduction: Money,
        /// Whether the federal return claims any credit for children or other dependents. Until 2024.
        claimed_federal_credit: bool,
        /// Whether federal AGI is no more than the limit. Until 2024.
        income_within_limit: bool,
        /// What the federal credit would be under its rules from 2017, before any limit by tax.
        old_federal_credit: Money,
        /// The part of it that would lower the tax.
        old_credit_against_tax: Money,
        /// The part of it that would be refunded.
        old_refunded_credit: Money,
        /// Both of those.
        old_credit: Money,
        /// The state's share of it.
        share_of_old_credit: Money,
        /// The least that the state gives for the children, if income is within the limit.
        least: Money,
    }
}

facts! {
    ny.person, scope = Person {
        /// Whether they owe the tax for commuter transport on their own business.
        owes_mobility_tax: bool,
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
        /// What was paid for the care of children under 4, if the city has a credit for it.
        care_costs_under_4: Money,
        /// The city credit for childcare.
        care_credit: Money,
        /// The city earned income credit.
        earned_income_credit: Money,
        /// The credit that takes away the city income tax of families with a low income. From 2025.
        tax_elimination_credit: Money,
        /// New York City tax withheld on every W-2.
        withheld: Money,
    }
}

facts! {
    // The city income tax elimination credit (Form IT-270), from 2025.
    ny.city_tax_elimination, scope = Return {
        /// Whether the answers in part 1 allow the credit.
        qualifies: bool,
        /// Up to this federal AGI, the credit is for all of the tax.
        income_limit: Money,
        /// How much federal AGI is over that.
        income_over_limit: Money,
        /// How far that is from the point where the credit ends.
        income_left: Money,
        /// The share of the tax that the credit is for.
        share: Rate,
        /// The other city credits that are paid out even when there is no tax.
        other_credits: Money,
        /// The city tax that is left after other credits.
        tax_left: Money,
    }
}

facts! {
    // How the credit for tax that other states charged on pay is worked out.
    ny.other_states, scope = Return {
        /// Whether another state charged tax on pay.
        is_taxed: bool,
        /// Whether the credit for that needs more than we can work out.
        is_unusual: bool,
        /// Whether two of them taxed the same pay, or are the same state.
        overlap: bool,
        /// What New York adds to all federal income, less what it takes off.
        changes: Money,
        /// New York tax after the household credit.
        tax_before_credit: Money,
        /// The credits for every state together.
        total: Money,
    }
}

facts! {
    // The credit for one of them.
    ny.other_state, scope = OtherStates {
        /// The pay that it taxed.
        pay: Money,
        /// The federal adjustments to income that it allowed.
        adjustments: Money,
        /// The income that it taxed, after those.
        income: Money,
        /// The tax that it charged.
        tax: Money,
        /// What was paid toward it before its return was filed.
        already_paid: Money,
        /// The income that it taxed, as a share of all income.
        share: Rate,
        /// That share of New York tax, which is the most that the credit can be.
        limit: Money,
        /// Its tax, up to the limit.
        up_to_limit: Money,
        /// The credits for all of the other states.
        from_the_rest: Money,
        /// What it pays back.
        overpaid: Money,
        /// What was still due to it.
        balance_due: Money,
    }
}

facts! {
    // Which other forms the return has.
    ny.needs, scope = Return {
        /// The claim for the credit for tax that another state charged.
        it112r: bool,
        /// The claim for the child credit.
        it213: bool,
        /// The claim for the credits for childcare.
        it216: bool,
        /// The claim for the credit that takes away the city income tax.
        it270: bool,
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
        /// Whether other states taxed more pay on a W-2 than the federal return does.
        more_taxed_elsewhere: bool,
        /// Whether the other states that took tax from a W-2 taxed more pay together than that.
        taxed_twice: bool,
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
        /// Whether anyone owes the tax for commuter transport on their own business.
        mobility_tax: bool,
        /// Whether interest from Build America Bonds could raise a household credit.
        bonds_in_household_credit: bool,
        /// Whether it could raise the child credit. Until 2024.
        bonds_in_child_credit: bool,
        /// Whether interest from Build America Bonds could raise the city's childcare credit.
        build_america_interest: bool,
        /// Whether a child is young enough for the child credit, but isn't a US citizen or national.
        /// From 2025.
        noncitizen_child: bool,
        /// Whether a child who is young enough for the child credit didn't live with the filer, whom the
        /// other parent lets claim them. Until 2024.
        released_child: bool,
        /// Whether it would change the child credit if a federal credit that came to nothing counts
        /// as claimed. Until 2024.
        unclear_federal_claim: bool,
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
        /// Whether a form is from another state, and the credit for its tax isn't simple.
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
        /// The tax for commuter transport.
        mobility_tax: bool,
        /// Interest from Build America Bonds that could raise a household credit.
        bonds_in_household_credit: bool,
        /// Interest from them that could raise the child credit. Until 2024.
        bonds_in_child_credit: bool,
        /// Interest from Build America Bonds that could raise the city's childcare credit.
        build_america_interest: bool,
        /// A child who may be of the wrong nationality for the child credit. From 2025.
        noncitizen_child: bool,
        /// A child who lived with the other parent, for the child credit. Until 2024.
        released_child: bool,
        /// A federal credit for children that came to nothing. Until 2024.
        unclear_federal_claim: bool,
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
        dependent::FACTS,
        child_credit_parts::FACTS,
        person::FACTS,
        city::FACTS,
        city_tax_elimination::FACTS,
        other_states::FACTS,
        other_state::FACTS,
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
        elimination::RULES,
        earned_income::RULES,
        payments::RULES,
        paperwork::RULES,
        resident_credit::RULES,
        copies::RULES,
        retirement::RULES,
        detect::RULES,
        gaps::RULES,
        dependents::RULES,
        bonds::RULES,
        care::RULES,
        child_credit::RULES,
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
