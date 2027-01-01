//! Federal rules, one file per topic. Can't read a state.
//!
//! So far this covers a single filer, or a couple filing jointly, with W-2 wages, interest,
//! dividends, simple retirement payments, Social Security and unemployment. `detect` notices
//! everything else, and `gaps` stops the return for it.

mod adjustments;
mod benefits;
mod care;
mod children;
mod deductions;
mod detect;
mod earned_income;
mod education;
mod gains;
mod gaps;
mod high_income;
mod hsa;
mod income;
mod ira;
mod itemized;
mod numbers;
mod paperwork;
mod payments;
pub mod retirement;
mod savings;
mod self_employment;
mod tax;
mod temporary;

use crate::engine::{Date, Dependent, Module, Money, Person, Rate, Return, facts};
use crate::facts::businesses;
use crate::facts::{
    Businesses, CarLoans, CareProviders, DividendForms, InterestForms, Students, W2s,
};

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
        /// What short-term sales brought in.
        short_term_proceeds: Money,
        /// What the investments sold in them had cost.
        short_term_cost: Money,
        /// What long-term sales brought in.
        long_term_proceeds: Money,
        /// What the investments sold in them had cost.
        long_term_cost: Money,
        /// The gain on short-term sales. Negative for a loss.
        short_term_sales_gain: Money,
        /// The gain on long-term sales. Negative for a loss.
        long_term_sales_gain: Money,
        /// Short-term losses from earlier years, as a positive amount.
        short_loss_carried: Money,
        /// Long-term losses from earlier years, as a positive amount.
        long_loss_carried: Money,
        /// The short-term gain, after losses from earlier years. Negative for a loss.
        short_term_gain: Money,
        /// The same for long-term gains, with what funds passed on.
        long_term_gain: Money,
        /// Both together.
        overall_gain: Money,
        /// The gain that counts as income, or as much of a loss as one year allows. Negative for a loss.
        capital_gain: Money,
        /// Taxable payments from IRAs.
        ira_distributions: Money,
        /// Taxable payments from pensions, annuities and retirement plans at work.
        pensions: Money,
        /// Everything that is taxed at the lower rates for dividends and capital gains.
        lower_rate_income: Money,
        /// Unemployment compensation.
        unemployment: Money,
        /// Income from anything else.
        other_income: Money,
        /// Everything on the lines for wages.
        total_wages: Money,
        /// IRA payments, if some of them aren't taxed.
        ira_payments_shown: Money,
        /// Other retirement payments, if some of them aren't taxed.
        pension_payments_shown: Money,
        /// Whether money was moved straight from an IRA to another plan.
        ira_rollover: bool,
        /// Whether money was moved straight from another plan.
        pension_rollover: bool,
        /// Whether gains and losses together come to a gain.
        has_overall_gain: bool,
        /// The same, when the long-term ones also do. Then the lower rates apply to some of it.
        has_long_term_gain: bool,
        /// Whether they come to a loss.
        has_overall_loss: bool,
        /// Whether only dividends, and no gain, can be taxed at the lower rates.
        has_only_qualified_dividends: bool,
        /// Whether nothing can.
        has_no_lower_rates: bool,
        /// Whether there are capital gains, all of them from funds.
        capital_gains_without_schedule_d: bool,
        /// Social Security benefits, before deciding how much is taxed.
        benefits: Money,
        /// All other income.
        income_without_benefits: Money,
        /// The income that decides how much of the benefits is taxed.
        income_for_benefits: Money,
        /// The part of the benefits that is taxed.
        taxable_benefits: Money,
        /// Total income.
        total_income: Money,
        /// What banks charged for taking savings out early.
        early_withdrawal_penalty: Money,
        /// The income that decides how much of IRA contributions can be deducted.
        ira_deduction_income: Money,
        /// How many people on the return have a retirement plan at work.
        people_with_work_plan: u32,
        /// How many people on the return used a health savings account.
        people_with_hsa: u32,
        /// Whether anyone who had money put into an HSA had a plan for a family.
        family_hsa: bool,
        /// How much of a shared HSA limit everyone on the return needs together.
        hsa_needed: Money,
        /// The deduction for putting money into health savings accounts.
        hsa_deduction: Money,
        /// The deduction for putting money into traditional IRAs.
        ira_deduction: Money,
        /// Student loan interest, up to the most that counts.
        student_loan_interest: Money,
        /// The part of it that can be deducted.
        student_loan_deduction: Money,
        /// Any other adjustments to income.
        adjustments: Money,
        /// The profit from every business.
        business_income: Money,
        /// Business income and unemployment.
        additional_income: Money,
        /// Social Security and Medicare tax on it.
        self_employment_tax: Money,
        /// The half of that tax that is deducted.
        half_self_employment_tax: Money,
        /// Pay and business profit, after half of the tax on it.
        earned_income: Money,
        /// Business profit after half of the tax on it.
        earned_business_income: Money,
        /// Business profit that a deduction is for.
        qualified_business_income: Money,
        /// The deduction for it, before looking at income.
        qualified_business_deduction: Money,
        /// That and the part for REIT dividends.
        business_deduction_before_limit: Money,
        /// Every adjustment to income.
        total_adjustments: Money,
        /// Adjusted gross income.
        agi: Money,
        /// Whether someone else claims the filer, not only whether they could.
        is_claimed: bool,
        /// The standard deduction.
        standard_deduction: Money,
        /// State and local income tax paid during the year, whichever year it was for.
        state_income_tax_paid: Money,
        /// Property tax paid on homes.
        property_tax_paid: Money,
        /// Both of those.
        state_taxes_paid: Money,
        /// How much of the state and local taxes can be itemized.
        state_tax_deduction: Money,
        /// Mortgage interest that can be itemized.
        mortgage_interest: Money,
        /// Money given to charity.
        gifts_of_money: Money,
        /// What things given to charity were worth.
        gifts_of_things: Money,
        /// Gifts to charity that can be itemized.
        charitable_gifts: Money,
        /// Medical costs paid.
        medical_expenses: Money,
        /// Medical costs up to this don't count.
        medical_floor: Money,
        /// How much of them can be itemized.
        medical_deduction: Money,
        /// Everything that can be itemized.
        itemized_deductions: Money,
        /// Whether the itemized deductions are used, because they are larger or were chosen.
        itemizes: bool,
        /// Whether someone chose to itemize although their standard deduction is larger.
        chose_smaller_deduction: bool,
        /// The itemized or standard deduction, whichever is used.
        deduction: Money,
        /// AGI over this lowers the senior deduction.
        senior_deduction_limit: Money,
        /// How far AGI is over it.
        senior_deduction_excess: Money,
        /// How much that takes off it.
        senior_deduction_reduction: Money,
        /// The deduction for each person who gets it.
        senior_deduction_each: Money,
        /// The deduction for each person who is 65 or older, which started in 2025.
        senior_deduction: Money,
        /// Qualified tips from every job.
        qualified_tips: Money,
        /// The same, if they all came from one employer.
        tips_from_one_employer: Money,
        /// The tips deduction before looking at income.
        full_tips_deduction: Money,
        /// AGI over this lowers it.
        tips_deduction_limit: Money,
        /// How far AGI is over it.
        tips_deduction_excess: Money,
        /// How many times that takes something off the deduction.
        tips_deduction_steps: Rate,
        /// How much it takes off.
        tips_deduction_reduction: Money,
        /// The deduction for tips.
        tips_deduction: Money,
        /// Qualified overtime pay from every job.
        qualified_overtime: Money,
        /// The overtime deduction before looking at income.
        full_overtime_deduction: Money,
        /// AGI over this lowers it.
        overtime_deduction_limit: Money,
        /// How far AGI is over it.
        overtime_deduction_excess: Money,
        /// How many times that takes something off the deduction.
        overtime_deduction_steps: Rate,
        /// How much it takes off.
        overtime_deduction_reduction: Money,
        /// The deduction for overtime pay.
        overtime_deduction: Money,
        /// Interest on every car loan that qualifies.
        car_loan_interest: Money,
        /// The car loan deduction before looking at income.
        full_car_loan_deduction: Money,
        /// AGI over this lowers it.
        car_loan_deduction_limit: Money,
        /// How far AGI is over it.
        car_loan_deduction_excess: Money,
        /// How many times that takes something off the deduction.
        car_loan_deduction_steps: Rate,
        /// How much it takes off.
        car_loan_deduction_reduction: Money,
        /// The deduction for car loan interest.
        car_loan_deduction: Money,
        /// The deductions for tips, overtime and car loan interest.
        temporary_deductions: Money,
        /// The deductions that started in 2025.
        additional_deductions: Money,
        /// Taxable income before the deduction for business income.
        income_before_business_deduction: Money,
        /// REIT dividends.
        reit_dividends: Money,
        /// The part of them that can be deducted.
        reit_deduction: Money,
        /// That income without what is taxed at the lower rates.
        income_without_lower_rates: Money,
        /// The most that can be deducted.
        business_deduction_limit: Money,
        /// The deduction for business income, so far only from REIT dividends.
        business_deduction: Money,
        /// Everything taken off AGI.
        total_deductions: Money,
        /// Taxable income.
        taxable_income: Money,
        /// Income tax, before credits.
        income_tax: Money,
        /// Credits that can only reduce the tax to zero.
        nonrefundable_credits: Money,
        /// The credit for foreign tax on dividends.
        foreign_tax_credit: Money,
        /// How many children were young enough for the credit for childcare.
        children_in_care: u32,
        /// What was paid for their care.
        care_costs: Money,
        /// What employers' plans paid for childcare. All of it is tax-free, or the return stops.
        care_benefits: Money,
        /// What the care that was given cost, with what those plans paid.
        care_costs_incurred: Money,
        /// The most costs that count for this many children.
        care_costs_limit: Money,
        /// What is left of that after the benefits.
        care_limit_after_benefits: Money,
        /// The costs, up to that.
        limited_care_costs: Money,
        /// What everyone on the return earned.
        earned_income_for_care: Money,
        /// The costs that count, which can't be more than either spouse earned.
        care_costs_that_count: Money,
        /// The share of them that is a credit, in percent.
        care_credit_percent: u32,
        /// The credit before looking at the tax.
        care_credit_before_limit: Money,
        /// The tax that it can lower.
        tax_for_care_credit: Money,
        /// The credit for childcare.
        care_credit: Money,
        /// The income at which no credit for college costs is left.
        education_credit_income_limit: Money,
        /// How far income is below it.
        education_credit_room: Money,
        /// How far below it the credits start to shrink.
        education_credit_income_range: Money,
        /// The share of the credits that income leaves. Zero if nobody studied.
        education_credit_rate: Rate,
        /// Every student's American opportunity credit, before looking at income.
        opportunity_credit_before_income: Money,
        /// The same, after it.
        opportunity_credit: Money,
        /// Whether a young filer can't have part of it refunded.
        loses_refundable_education_credit: bool,
        /// The part that can be refunded.
        refundable_opportunity_credit: Money,
        /// The part that can only lower the tax to zero.
        nonrefundable_opportunity_credit: Money,
        /// Every student's costs for the lifetime learning credit.
        lifetime_costs: Money,
        /// Those that count.
        lifetime_costs_that_count: Money,
        /// The lifetime learning credit, before looking at income.
        lifetime_credit_before_income: Money,
        /// The same, after it.
        lifetime_credit: Money,
        /// The tax that the credits for college costs can lower.
        tax_for_education_credits: Money,
        /// The credits for college costs that can only lower the tax to zero.
        education_credits: Money,
        /// What people on the return took out of retirement accounts lately, which lowers the credit
        /// for saving. Zero if there is no such credit.
        savings_withdrawals: Money,
        /// What was saved for retirement that counts for the credit.
        savings_that_count: Money,
        /// The share of it that is a credit. Zero if nobody can have it.
        savings_credit_rate: Rate,
        /// The credit before looking at the tax.
        savings_credit_before_limit: Money,
        /// The tax that it can lower.
        tax_for_savings_credit: Money,
        /// The credit for saving for retirement.
        savings_credit: Money,
        /// The credits on Schedule 3 that can only lower the tax to zero.
        schedule_3_credits: Money,
        /// Income that counts for alternative minimum tax.
        minimum_tax_income: Money,
        /// The minimum tax before the regular tax is taken off.
        minimum_tax_before_regular_tax: Money,
        /// Alternative minimum tax.
        alternative_minimum_tax: Money,
        /// Wages that Medicare tax is on.
        medicare_wages: Money,
        /// Above this, they have an extra tax.
        medicare_wages_limit: Money,
        /// How far they are above it.
        medicare_wages_over_limit: Money,
        /// The extra Medicare tax on high wages.
        additional_medicare_tax_on_wages: Money,
        /// Business income that the regular Medicare tax is on.
        medicare_self_employment: Money,
        /// What is left of the limit after wages.
        medicare_limit_left: Money,
        /// Business income over that.
        medicare_self_employment_over_limit: Money,
        /// The extra Medicare tax on it.
        additional_medicare_tax_on_self_employment: Money,
        /// Both together.
        additional_medicare_tax: Money,
        /// Interest, dividends and capital gains.
        investment_income: Money,
        /// The part of the itemized state income tax that is for investment income.
        investment_tax_deduction: Money,
        /// Everything taken off investment income.
        investment_deductions: Money,
        /// Net investment income.
        net_investment_income: Money,
        /// AGI over this has a tax on investment income.
        investment_tax_agi_limit: Money,
        /// How far AGI is over it.
        agi_over_investment_tax_limit: Money,
        /// The investment income that is taxed.
        taxed_investment_income: Money,
        /// The tax on it when AGI is high.
        net_investment_income_tax: Money,
        /// The extra tax on early withdrawals from retirement plans.
        early_withdrawal_tax: Money,
        /// Any other taxes.
        other_taxes: Money,
        /// Income tax and the minimum tax.
        tax_before_credits: Money,
        /// Every credit that can only lower the tax to zero.
        total_nonrefundable_credits: Money,
        /// What is left after them.
        tax_after_credits: Money,
        /// Every tax that credits don't lower.
        total_other_taxes: Money,
        /// Total tax.
        total_tax: Money,
        /// Federal tax withheld on every W-2.
        withheld_from_wages: Money,
        /// Federal tax withheld on every 1099.
        withheld_on_1099s: Money,
        /// Medicare tax withheld.
        medicare_withheld: Money,
        /// The Medicare tax that everyone pays.
        regular_medicare_tax: Money,
        /// The extra Medicare tax that employers withheld.
        additional_medicare_withheld: Money,
        /// Estimated tax paid, with any refund applied from the year before.
        estimated_payments: Money,
        /// What was paid when asking for more time to file.
        extension_payment: Money,
        /// The credit for Social Security tax withheld above the most that anyone owes.
        excess_social_security_credit: Money,
        /// Payments other than tax withheld and estimated tax.
        other_payments: Money,
        /// The investment income that counts for the earned income credit.
        investment_income_for_credit: Money,
        /// The children who count for the earned income credit. Zero if AGI is over the highest limit,
        /// because then nobody is asked about them.
        earned_income_credit_children: u32,
        /// AGI and wages must be under this to get the credit with that many children.
        earned_income_credit_income_limit: Money,
        /// The credit starts falling when AGI is over this.
        earned_income_credit_falls_from: Money,
        /// The earned income credit that their wages alone would give. Zero if their income, age or
        /// investments rule it out.
        earned_income_credit_for_wages: Money,
        /// The earned income credit, before the tests that aren't about amounts or age.
        possible_earned_income_credit: Money,
        /// Whether one of those tests rules it out.
        barred_from_earned_income_credit: bool,
        /// The earned income credit.
        earned_income_credit: Money,
        /// Whether to tell the IRS that they don't claim it, so that it doesn't ask why.
        forgoes_earned_income_credit: bool,
        /// Any other credits that are paid out even when there is no tax.
        refundable_credits: Money,
        /// The children who count for the child tax credit.
        children_for_tax_credit: u32,
        /// The other dependents, who count for a smaller credit.
        other_dependents: u32,
        /// Whether there are more dependents than Form 1040 has room for.
        over_four_dependents: bool,
        /// Whether nobody on the return has the Social Security number that the child tax credit needs.
        misses_number_for_child_tax_credit: bool,
        /// The child tax credit before any limit.
        full_child_tax_credit: Money,
        /// The credit for other dependents before any limit.
        full_credit_for_other_dependents: Money,
        /// Both credits before any limit.
        full_child_credits: Money,
        /// They fall when AGI is over this.
        child_credits_agi_limit: Money,
        /// How far over it AGI is, rounded up to the next $1,000.
        agi_over_child_credits_limit: Money,
        /// What a high income takes off them.
        child_credits_reduction: Money,
        /// What is left of them.
        child_credits_after_income: Money,
        /// The tax that is left for them to lower.
        tax_for_child_credits: Money,
        /// The part that lowers the tax.
        child_credits: Money,
        /// The part that is more than the tax.
        child_credits_not_used: Money,
        /// The most that could be refunded for these children.
        most_refundable_child_tax_credit: Money,
        /// What is left to refund, before looking at income.
        refundable_child_tax_credit_left: Money,
        /// The wages that count toward the refund.
        wages_for_child_tax_credit: Money,
        /// Whether any do.
        enough_wages_for_child_tax_credit: bool,
        /// Whether three children or more count for the child tax credit.
        has_three_children_for_tax_credit: bool,
        /// The refund that wages allow.
        refundable_child_tax_credit_for_wages: Money,
        /// Whether Social Security and Medicare tax could make the refund larger.
        payroll_tax_counts: bool,
        /// The part of payroll tax from pay, with half of any extra Medicare tax on a business.
        payroll_tax_on_wages: Money,
        /// Social Security and Medicare tax that their employers withheld.
        payroll_tax: Money,
        /// The other refunded credits that come off it.
        credits_against_payroll_tax: Money,
        /// Social Security and Medicare tax, less those credits.
        payroll_tax_over_credits: Money,
        /// The refund that their income allows.
        refundable_child_tax_credit_for_income: Money,
        /// The part of the child tax credit that is refunded.
        refunded_child_tax_credit: Money,
        /// Those credits, with the payments other than tax withheld and estimated tax.
        other_payments_and_credits: Money,
        /// All the tax withheld.
        total_withheld: Money,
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
        /// Whether they run more than one business.
        has_several_businesses: bool,
        /// Whether more than one of them has a home office.
        has_several_home_offices: bool,
        /// What all their businesses were paid.
        business_gross_income: Money,
        /// The profit from all their businesses.
        self_employment_profit: Money,
        /// The part of it that the tax is on.
        net_self_employment: Money,
        /// The same, or zero if it is too little to be taxed.
        taxed_self_employment: Money,
        /// Pay from employers that Social Security tax is on.
        social_security_pay: Money,
        /// How much more they could earn before Social Security tax stops.
        social_security_room: Money,
        /// Social Security tax on their business.
        self_employment_social_security: Money,
        /// Medicare tax on it.
        self_employment_medicare: Money,
        /// Both together.
        self_employment_tax: Money,
        /// The half of it that is deducted.
        half_self_employment_tax: Money,
        /// Whether they count as 65 or older at the end of the year.
        is_65: bool,
        /// What they put into health savings accounts outside their pay.
        hsa_contributions: Money,
        /// What went into them through their jobs.
        employer_hsa: Money,
        /// What they took out of them.
        hsa_withdrawals: Money,
        /// Everything that went in, to the cent.
        hsa_put_in: Money,
        /// Whether money went in or out.
        has_hsa: bool,
        /// Whether money went in while they had a plan for a family themselves.
        own_family_plan: bool,
        /// Whether money went in and they count as having a plan for a family.
        family_hsa: bool,
        /// Whether money went in and their plan covers only them.
        self_only_hsa: bool,
        /// What their age adds to the limit.
        hsa_more_for_age: Money,
        /// The same, when the form has a line of its own for it.
        hsa_more_on_line_7: Money,
        /// The limit for their kind of plan, before sharing it with a spouse.
        hsa_limit_for_coverage: Money,
        /// How much of a shared limit they need.
        hsa_needed: Money,
        /// Their share of that limit.
        hsa_share: Money,
        /// The most that can go into their accounts.
        hsa_limit: Money,
        /// What is left of it after what went in through their jobs.
        hsa_limit_left: Money,
        /// What they can deduct.
        hsa_deduction: Money,
        /// Whether they need parts of the form that we can't fill in.
        unusual_hsa: bool,
        /// Whether more went in than the limit.
        excess_hsa: bool,
        /// What they earned, which limits the credit for childcare.
        earned_income_for_care: Money,
        /// What their spouse earned, or they did if they don't file jointly.
        other_earned_income_for_care: Money,
        /// What they put into IRAs of either kind, if they can have the credit for saving.
        ira_savings: Money,
        /// What they saved from their pay in plans at work, if they can have it.
        deferrals_for_credit: Money,
        /// Both together.
        savings_for_credit: Money,
        /// What is left after recent withdrawals.
        savings_after_withdrawals: Money,
        /// The part of that which counts.
        savings_that_count: Money,
        /// Whether they have a retirement plan at work.
        has_work_plan: bool,
        /// What they put into traditional IRAs.
        ira_contributions: Money,
        /// The most they can put into IRAs, for their age.
        ira_limit: Money,
        /// The most they could deduct at this income.
        most_ira_deduction: Money,
        /// What they can deduct.
        ira_deduction: Money,
        /// What they put in and can't deduct.
        nondeductible_ira: Money,
        /// Whether we can't work out their deduction.
        unusual_ira: bool,
        /// Whether they put in more than they can.
        excess_ira: bool,
        /// Whether they also took money out in a year when they can't deduct all they put in.
        nondeductible_ira_and_payment: bool,
        /// Their tips that count.
        qualified_tips: Money,
        /// Their overtime pay that counts.
        qualified_overtime: Money,
        /// Their part of the senior deduction.
        senior_deduction: Money,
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
        /// Whether one employer withheld more Social Security tax than anyone owes.
        employer_over_social_security_limit: bool,
        /// The Social Security tax withheld above the most that anyone owes.
        excess_social_security: Money,
    }
}

facts! {
    us.dependent, scope = Dependent {
        /// Whether they are a full-time student from 19 to 23.
        student_under_24: bool,
        /// Whether their age only fits because they are disabled.
        counts_as_disabled: bool,
        /// Whether their age allows them to be a qualifying child.
        right_age: bool,
        /// Whether they are a child of a kind that we can handle.
        supported: bool,
        /// Whether they are the filer's child whom the other parent, who had them for longer, lets the
        /// filer claim with Form 8332.
        claimed_by_release: bool,
        /// Whether they are the filer's child who lived with the filer for longer, and whom the other parent
        /// claims because the filer signed Form 8332.
        released_to_other_parent: bool,
        /// Whether Form 1040 needs their name beside the filing status, because nobody who is a dependent
        /// makes the filer a head of household.
        named_for_status: bool,
        /// Whether the tests for a relative apply to them, not the ones for a child.
        is_relative: bool,
        /// Whether they pass the tests for a relative.
        supported_relative: bool,
        /// Whether they are a dependent, as a child or a relative.
        counts: bool,
        /// Whether their home was with the filer for more than half of the year.
        at_home: bool,
        /// Whether the filer kept up the home of this parent, who lived somewhere else.
        parent_with_own_home: bool,
        /// Whether they count for the child tax credit, not for the smaller credit.
        counts_for_child_tax_credit: bool,
        /// Whether they count for the earned income credit.
        counts_for_earned_income_credit: bool,
        /// Whether Schedule EIC can list them. It has room for the first three who can be.
        can_be_on_schedule_eic: bool,
        /// Whether they were under 13 for part of the year, so that paying for their care can count.
        can_be_in_care: bool,
        /// What was paid for their care.
        care_costs: Money,
        /// The same, in whole dollars.
        care_costs_shown: Money,
        /// The year they were born.
        birth_year: u32,
        /// The months they lived with the filer in the US.
        months_at_home: u32,
        /// Whether those months are too few for more than half of the year, which the filer said it was.
        too_few_months: bool,
    }
}

facts! {
    us.w2, scope = W2s {
        /// The digits of the employer's number, however it was typed.
        employer: String,
    }
}

facts! {
    // Which forms the return has.
    us.needs, scope = Return {
        /// A business.
        schedule_c: bool,
        /// Self-employment tax.
        schedule_se: bool,
        /// Unemployment and adjustments to income.
        schedule_1: bool,
        /// The deductions that started in 2025.
        schedule_1a: bool,
        /// Other taxes.
        schedule_2: bool,
        /// Credits.
        schedule_3: bool,
        /// Credits for children.
        schedule_8812: bool,
        /// The credit for childcare.
        form_2441: bool,
        /// The credits for college costs.
        form_8863: bool,
        /// The credit for saving for retirement.
        form_8880: bool,
        /// The children for the earned income credit.
        schedule_eic: bool,
        /// Interest and dividends.
        schedule_b: bool,
        /// Sales of investments, and losses from earlier years.
        schedule_d: bool,
        /// The extra Medicare tax.
        form_8959: bool,
        /// The tax on investment income.
        form_8960: bool,
        /// The minimum tax.
        form_6251: bool,
        /// IRA contributions that can't be deducted.
        form_8606: bool,
        /// Health savings accounts.
        form_8889: bool,
        /// The deduction for REIT dividends.
        form_8995: bool,
        /// The same, for higher incomes.
        form_8995a: bool,
    }
}

facts! {
    us.interest_form, scope = InterestForms {
        /// The interest on it that Schedule B lists.
        listed: Money,
    }
}

facts! {
    us.dividend_form, scope = DividendForms {
        /// The dividends on it that Schedule B lists.
        listed: Money,
    }
}

facts! {
    us.car_loan, scope = CarLoans {
        /// The interest on it that can be deducted.
        interest: Money,
        /// The same, as Schedule 1-A lists it.
        listed: Money,
    }
}

facts! {
    us.care_provider, scope = CareProviders {
        /// What they were paid, in whole dollars.
        amount_shown: Money,
    }
}

facts! {
    us.business_cost, scope = businesses::Costs {
        /// The cost in whole dollars.
        listed: Money,
    }
}

facts! {
    us.business, scope = Businesses {
        /// Its part of what the deduction for business income is for.
        qualified_income: Money,
        /// What the business was paid.
        gross_income: Money,
        /// What driving for the business counts for, with parking and tolls.
        car_costs: Money,
        /// The part of the cost of meals that can be deducted.
        deductible_meals: Money,
        /// Advertising.
        advertising: Money,
        /// Commissions and fees.
        commissions: Money,
        /// Contract labor.
        contract_labor: Money,
        /// Insurance, other than for health.
        insurance: Money,
        /// Legal and professional services.
        professional: Money,
        /// Office costs.
        office: Money,
        /// Supplies.
        supplies: Money,
        /// Taxes and licenses.
        taxes: Money,
        /// Travel.
        travel: Money,
        /// Utilities.
        utilities: Money,
        /// Rent for equipment.
        equipment_rent: Money,
        /// Other rent.
        rent: Money,
        /// Repairs and maintenance.
        repairs: Money,
        /// Interest, but not on a mortgage.
        interest: Money,
        /// Every other cost.
        other_costs: Money,
        /// Every cost.
        total_costs: Money,
        /// What is left after those costs, before a home office. A loss is below zero.
        tentative_profit: Money,
        /// What part of the home counts for.
        home_office: Money,
        /// What is left after all of it. A loss is below zero.
        profit: Money,
    }
}

facts! {
    us.student, scope = Students {
        /// Whether the American opportunity credit was claimed for them in fewer than four earlier years.
        has_opportunity_years_left: bool,
        /// Whether that is so, and they studied at least half-time for a degree.
        studies_for_degree: bool,
        /// Whether that is so too, and they hadn't finished four years of college before.
        in_first_four_years: bool,
        /// Whether they can have the American opportunity credit.
        can_have_opportunity_credit: bool,
        /// Their costs that count for it.
        opportunity_costs: Money,
        /// The part of them of which only a share is a credit.
        opportunity_costs_over_full: Money,
        /// That share.
        opportunity_credit_over_full: Money,
        /// Their American opportunity credit, before looking at income.
        opportunity_credit: Money,
        /// Their costs that count for the lifetime learning credit.
        lifetime_costs: Money,
    }
}

facts! {
    us.found, scope = Return {
        /// Whether a business has something that we can't handle.
        unusual_business: bool,
        /// Tips that someone got in their own business.
        business_tips: bool,
        /// Whether a business lost money.
        business_loss: bool,
        /// Whether income is too high for the short form for the business deduction.
        business_over_limit: bool,
        /// Whether rounding decides if there is self-employment tax.
        unclear_self_employment: bool,
        /// Whether sales of investments need more than their totals.
        unusual_sales: bool,
        /// Whether there is enough money abroad to need a form that we can't fill in.
        large_foreign_assets: bool,
        /// Whether the credits for college costs need more than we can do.
        unusual_education: bool,
        /// Whether a young filer's age depends on how the IRS counts a birthday on January 1.
        unclear_student_age: bool,
        /// Whether childcare costs need more than we can do.
        unusual_care: bool,
        /// Whether childcare cost more than the people who gave it were paid.
        unmatched_care: bool,
        /// Whether childcare benefits need more than we can do, such as when some are taxable.
        unusual_care_benefits: bool,
        /// Whether what someone paid for childcare seems to include what an employer's plan paid.
        unmatched_care_benefits: bool,
        /// Whether spouses took money out of retirement accounts in a year when they didn't file jointly.
        unusual_savings_withdrawals: bool,
        /// Whether some unemployment compensation may not be taxable.
        unusual_unemployment: bool,
        /// Whether a health savings account needs more than we can do.
        unusual_hsa: bool,
        /// Whether more went into someone's health savings accounts than the limit.
        excess_hsa: bool,
        /// Whether a W-2 shows a health savings account that nobody told us about.
        unmentioned_hsa: bool,
        /// Whether we can't work out the deduction for IRA contributions.
        unusual_ira: bool,
        /// Whether anyone put more into IRAs than they can.
        excess_ira: bool,
        /// Whether anyone took money out of an IRA and put in some that they can't deduct.
        nondeductible_ira_and_payment: bool,
        /// Whether some student loan interest may not count.
        limited_student_loan: bool,
        /// Whether the usual worksheet might be wrong for taxable Social Security benefits.
        unusual_benefits: bool,
        /// Whether the return is anything but one single person's, or a couple's joint return.
        other_status: bool,
        /// Whether someone else can claim anyone on the return.
        claimed_by_someone: bool,
        /// Whether that is so for a return that isn't one single person's without dependents.
        unusual_claimed_filer: bool,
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
        /// Whether a dependent is someone we can't handle.
        unusual_dependent: bool,
        /// Whether a child was there for fewer months than more than half of the year takes.
        too_few_months: bool,
        /// Whether anyone is listed as a dependent.
        listed_dependents: bool,
        /// Whether a child is listed, not only relatives.
        listed_children: bool,
        /// Whether a dependent, not only a child whom the other parent claims, can make the filer a head of
        /// household, if they paid for the home.
        head_by_dependent: bool,
        /// Whether the filer kept up a home for someone who makes them a head of household.
        kept_up_a_home: bool,
        /// Whether someone with children might get the earned income credit for them.
        children_with_low_income: bool,
        /// Whether a single person could file as a head of household instead.
        single_with_children: bool,
        /// Whether the IRS refused the credits for children before.
        child_credits_refused: bool,
        /// Whether income and age allow the earned income credit.
        low_earned_income: bool,
        /// Whether every test about amounts allows it too.
        earned_income_credit_income: bool,
        /// Whether too much Social Security tax was withheld from anyone.
        excess_social_security: bool,
        /// Whether one employer withheld too much of it, which the return can't fix.
        employer_over_social_security_limit: bool,
    }
}

facts! {
    // Each is always false. When it can't be, the return stops.
    us.unhandled, scope = Return {
        /// A business with something that we can't handle.
        unusual_business: bool,
        /// Tips that someone got in their own business.
        business_tips: bool,
        /// A business that lost money.
        business_loss: bool,
        /// Income too high for the short form for the business deduction.
        business_over_limit: bool,
        /// Business income that rounding puts at the least that is taxed.
        unclear_self_employment: bool,
        /// College costs that need more than we can do.
        unusual_education: bool,
        /// A young filer whose age isn't clear.
        unclear_student_age: bool,
        /// Childcare costs that need more than we can do.
        unusual_care: bool,
        /// Childcare that cost more than the people who gave it were paid.
        unmatched_care: bool,
        /// Childcare benefits that need more than we can do.
        unusual_care_benefits: bool,
        /// Childcare costs that seem to include what an employer's plan paid.
        unmatched_care_benefits: bool,
        /// Retirement withdrawals that lower each spouse's credit for saving differently.
        unusual_savings_withdrawals: bool,
        /// Digital assets that someone got or disposed of.
        digital_assets: bool,
        /// Estimated payments that need a former spouse's number, or a statement about a former name.
        payments_under_another_name: bool,
        /// Unemployment compensation of which some may not be taxable.
        unusual_unemployment: bool,
        /// A health savings account that needs more than we can do.
        unusual_hsa: bool,
        /// More money put into health savings accounts than the limit.
        excess_hsa: bool,
        /// A health savings account on a W-2 that nobody told us about.
        unmentioned_hsa: bool,
        /// IRA contributions whose deduction we can't work out.
        unusual_ira: bool,
        /// More money put into IRAs than the limit.
        excess_ira: bool,
        /// Money taken out of an IRA beside some put in that can't be deducted.
        nondeductible_ira_and_payment: bool,
        /// A student loan whose interest may not count.
        limited_student_loan: bool,
        /// Social Security benefits that need more than the usual worksheet.
        unusual_benefits: bool,
        /// A filing status that we can't handle.
        other_status: bool,
        /// A dependent we can't handle.
        dependents: bool,
        /// A single person who could be a head of household.
        single_with_children: bool,
        /// Someone whose own number came too late for the credits for children.
        late_number: bool,
        /// Two answers about how long a child was there that can't both be right.
        months_at_home: bool,
        /// Credits for children that the IRS refused before.
        child_credits: bool,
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
        /// Sales of investments that need more than their totals.
        unusual_sales: bool,
        /// Dealings with a trust abroad.
        foreign_trust: bool,
        /// A foreign fund, or a large part of a foreign company or partnership.
        foreign_fund_or_company: bool,
        /// Enough money abroad to need a form that we can't fill in.
        large_foreign_assets: bool,
        /// The tax on a child's investment income.
        child_with_investment_income: bool,
        /// Health insurance from a Marketplace.
        marketplace_insurance: bool,
        /// An earned income credit that the IRS refused before.
        earned_income_credit: bool,
        /// Too much Social Security tax withheld by one employer.
        excess_social_security: bool,
    }
}

pub const MODULE: Module = Module {
    facts: &[
        FACTS,
        needs::FACTS,
        interest_form::FACTS,
        dividend_form::FACTS,
        car_loan::FACTS,
        care_provider::FACTS,
        business::FACTS,
        business_cost::FACTS,
        student::FACTS,
        person::FACTS,
        dependent::FACTS,
        w2::FACTS,
        found::FACTS,
        unhandled::FACTS,
    ],
    rules: &[
        income::RULES,
        gains::RULES,
        self_employment::RULES,
        hsa::RULES,
        care::RULES,
        savings::RULES,
        education::RULES,
        ira::RULES,
        adjustments::RULES,
        benefits::RULES,
        itemized::RULES,
        deductions::RULES,
        tax::RULES,
        temporary::RULES,
        high_income::RULES,
        earned_income::RULES,
        children::RULES,
        payments::RULES,
        paperwork::RULES,
        retirement::RULES,
        detect::RULES,
        gaps::RULES,
    ],
    params: &[numbers::PARAMS],
    outcomes: &[
        self_employment::BUSINESS_COST_KIND_OUTCOMES,
        detect::W2_CODE_OUTCOMES,
        detect::BOX14_KIND_OUTCOMES,
        retirement::RETIREMENT_CODE_OUTCOMES,
        itemized::DEDUCTION_KIND_OUTCOMES,
        hsa::HSA_COVERAGE_OUTCOMES,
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
