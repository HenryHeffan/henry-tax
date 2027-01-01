//! Numbers that change every year. The sources are in `params/us`.

use crate::engine::params;
use crate::facts::FilingStatus;

/// How many children count for the earned income credit. More than three are like three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChildCount {
    NoChildren,
    OneChild,
    TwoChildren,
    ThreeChildren,
}

impl ChildCount {
    pub const fn new(children: u32) -> Self {
        match children {
            0 => Self::NoChildren,
            1 => Self::OneChild,
            2 => Self::TwoChildren,
            _ => Self::ThreeChildren,
        }
    }
}

params! {
    us, from = "params/us", years = 2023..=2025 {
        /// What each mile driven for a business counts for, in dollars.
        mileage_rate: Rate,
        /// The part of the cost of business meals that can be deducted.
        meals_rate: Rate,
        /// What each square foot of a home office counts for, by the simplified method.
        home_office_rate: Money,
        /// The most square feet that count.
        home_office_most_area: u32,
        /// The part of a business profit that Social Security and Medicare tax is on.
        self_employment_income_rate: Rate,
        /// Below this, nobody owes that tax.
        self_employment_least: Money,
        /// The most pay in a year that Social Security tax is on.
        social_security_wage_limit: Money,
        /// Social Security tax for the self-employed.
        self_employment_social_security_rate: Rate,
        /// Medicare tax for the self-employed.
        self_employment_medicare_rate: Rate,
        /// The part of both that can be deducted.
        self_employment_deduction_rate: Rate,
        /// The most that losses on investments can lower other income by.
        capital_loss_limit: Money by FilingStatus,
        /// The most student loan interest that can be deducted.
        student_loan_limit: Money,
        /// Income over this lowers the deduction.
        student_loan_start: Money by FilingStatus,
        /// The deduction is gone when income is over it by this much.
        student_loan_step: Money by FilingStatus,
        /// The most that anyone under 50 can put into IRAs.
        ira_limit: Money,
        /// The most that anyone who is 50 or older can put into IRAs.
        ira_limit_at_50: Money,
        /// People born before this year are 50 or older. The one day that is unclear is January 1 of it.
        born_before_year_for_50: u32,
        /// The IRA deduction is gone at this income, for someone with a retirement plan at work.
        ira_deduction_end: Money by FilingStatus,
        /// The same, for someone without one whose spouse has one.
        ira_deduction_end_spouse_has_plan: Money,
        /// How far below that income the deduction starts to shrink, for someone with a plan.
        ira_deduction_range: Money by FilingStatus,
        /// The same, for someone without one whose spouse has one.
        ira_deduction_range_spouse_has_plan: Money,
        /// How much can be deducted for each dollar below that income.
        ira_deduction_rate: Rate by FilingStatus,
        /// The same, from age 50.
        ira_deduction_rate_at_50: Rate by FilingStatus,
        /// The same, for someone without a plan whose spouse has one.
        ira_deduction_rate_spouse_has_plan: Rate,
        /// The same, from age 50.
        ira_deduction_rate_spouse_has_plan_at_50: Rate,
        /// The least that can be deducted below that income.
        ira_deduction_least: Money,
        /// The most that can go into an HSA for someone whose plan covers only them.
        hsa_limit_for_one_person: Money,
        /// The most that can go into HSAs when the plan covers a family.
        hsa_limit_for_family: Money,
        /// What age adds to the limit.
        hsa_more_at_55: Money,
        /// People born before this year are 55 or older. The one day that is unclear is January 1 of it.
        born_before_year_for_55: u32,
        /// What each spouse gets of one family limit, unless they agree otherwise.
        hsa_even_share: Rate,
        /// A relative with this much income or more can't be a dependent.
        relative_income_limit: Money,
        /// Children born after January 1 of this year were under 13 for at least part of the year.
        first_birth_year_turning_13: u32,
        /// The most childcare costs that count for one child.
        care_costs_most_for_one: Money,
        /// The most that count for two or more.
        care_costs_most: Money,
        /// The most childcare benefits from employers that can be tax-free.
        care_benefits_limit: Money,
        /// The share of childcare costs that is a credit, at the lowest incomes.
        care_credit_highest_percent: u32,
        /// The same, at the highest incomes.
        care_credit_lowest_percent: u32,
        /// The share falls when income is over this.
        care_credit_percent_falls_from: Money,
        /// It falls by one percent for each of these.
        care_credit_income_step: Money,
        /// The most that counts for each person's credit for saving for retirement.
        savings_credit_most: Money,
        /// Someone born after January 1 of this year is too young for it.
        savings_credit_last_birth_year: u32,
        /// The share of savings that is a credit, at the lowest incomes.
        savings_credit_highest_rate: Rate,
        /// The same, at incomes over the first limit.
        savings_credit_middle_rate: Rate,
        /// The same, at incomes over the second limit.
        savings_credit_lowest_rate: Rate,
        /// The highest income with the highest rate.
        savings_credit_highest_rate_limit: Money by FilingStatus,
        /// The highest income with the middle rate.
        savings_credit_middle_rate_limit: Money by FilingStatus,
        /// The highest income with any credit.
        savings_credit_limit: Money by FilingStatus,
        /// The most costs for a student that count for the American opportunity credit.
        opportunity_credit_costs_most: Money,
        /// The costs of which all are a credit.
        opportunity_credit_full_costs: Money,
        /// The share of the rest that is.
        opportunity_credit_rate: Rate,
        /// The share of the credit that can be refunded.
        opportunity_credit_refundable_rate: Rate,
        /// The most costs that count for the lifetime learning credit, for everyone together.
        lifetime_credit_costs_most: Money,
        /// The share of them that is a credit.
        lifetime_credit_rate: Rate,
        /// Neither credit is left at this income.
        education_credit_limit: Money by FilingStatus,
        /// How far below that income they start to shrink.
        education_credit_range: Money by FilingStatus,
        /// The standard deduction for someone under 65, not blind and not a dependent.
        basic_standard_deduction: Money by FilingStatus,
        /// The least of it for someone who can be claimed as a dependent.
        dependent_deduction_least: Money,
        /// What is added to what they earned, if that gives more.
        dependent_deduction_more: Money,
        /// What age and blindness each add to it, for each person.
        extra_standard_deduction: Money by FilingStatus,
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
        /// AGI and wages must be under this to get the earned income credit.
        earned_income_credit_limit: Money by ChildCount,
        /// The same, for a couple filing jointly.
        earned_income_credit_limit_joint: Money by ChildCount,
        /// How fast that credit rises with income.
        earned_income_credit_rate: Rate by ChildCount,
        /// It stops rising when wages reach this.
        earned_income_credit_full_income: Money by ChildCount,
        /// The most it can be, before rounding.
        earned_income_credit_most: Money by ChildCount,
        /// It starts falling when income is over this.
        earned_income_credit_phase_out_start: Money by ChildCount,
        /// The same, for a couple filing jointly.
        earned_income_credit_phase_out_start_joint: Money by ChildCount,
        /// How fast it falls.
        earned_income_credit_phase_out_rate: Rate by ChildCount,
        /// With more investment income than this, there is no such credit.
        earned_income_credit_investment_limit: Money,
        /// Children born in this year or later are under 17.
        first_birth_year_under_17: u32,
        /// Children born in this year or later are under 18.
        first_birth_year_under_18: u32,
        /// Children born in this year or later are under 19.
        first_birth_year_under_19: u32,
        /// Children born in this year or later are under 24.
        first_birth_year_under_24: u32,
        /// Nobody born later can be on the return.
        last_birth_year: u32,
        /// The child tax credit for each child.
        child_tax_credit: Money,
        /// The credit for each other dependent.
        credit_for_other_dependents: Money,
        /// Both credits start falling when AGI is over this.
        child_credits_phase_out_start: Money by FilingStatus,
        /// How fast they fall, for each $1,000 or part of it.
        child_credits_phase_out_rate: Rate,
        /// The most of the child tax credit that can be refunded for each child.
        refundable_child_tax_credit: Money,
        /// Only wages over this count toward the refund.
        refundable_child_tax_credit_income_floor: Money,
        /// The share of those wages that can be refunded.
        refundable_child_tax_credit_rate: Rate,
        /// The most Social Security tax that anyone owes on wages.
        social_security_tax_limit: Money,
        /// The most that someone under 50 can put into most retirement plans at work.
        elective_deferral_limit: Money,
        /// The most that someone under 50 can put into a SIMPLE plan.
        simple_deferral_limit: Money,
        /// Medicare wages over this have an extra tax.
        additional_medicare_tax_threshold: Money by FilingStatus,
        /// The rate of that extra tax.
        additional_medicare_tax_rate: Rate,
        /// The rate of the Medicare tax that everyone pays on wages.
        medicare_tax_rate: Rate,
        /// Wages on one W-2 over this have the extra tax withheld.
        medicare_withholding_threshold: Money,
        /// Investment income has an extra tax when AGI is over this.
        net_investment_income_tax_threshold: Money by FilingStatus,
        /// The rate of that extra tax.
        net_investment_income_tax_rate: Rate,
        /// The income that alternative minimum tax leaves out.
        minimum_tax_exemption: Money by FilingStatus,
        /// The income where that starts to shrink.
        minimum_tax_phase_out_start: Money by FilingStatus,
        /// How fast it shrinks.
        minimum_tax_phase_out_rate: Rate,
        /// The income where the higher minimum tax rate starts.
        minimum_tax_higher_rate_start: Money by FilingStatus,
        /// The lower minimum tax rate.
        minimum_tax_rate: Rate,
        /// The higher minimum tax rate.
        minimum_tax_higher_rate: Rate,
        /// What is taken off after using the higher rate on the whole amount.
        minimum_tax_higher_rate_subtraction: Money by FilingStatus,
        /// The deduction for each person who is 65 or older.
        senior_deduction_amount: Money in 2025..,
        /// The income where it starts to shrink.
        senior_deduction_phase_out_start: Money by FilingStatus in 2025..,
        /// How fast it shrinks.
        senior_deduction_phase_out_rate: Rate in 2025..,
        /// The most tips that can be deducted.
        tips_deduction_most: Money in 2025..,
        /// The income where that deduction starts to shrink.
        tips_deduction_phase_out_start: Money by FilingStatus in 2025..,
        /// How much it shrinks for each full $1,000 of income over that.
        tips_deduction_phase_out_step: Money in 2025..,
        /// The most overtime pay that can be deducted.
        overtime_deduction_most: Money by FilingStatus in 2025..,
        /// The income where that deduction starts to shrink.
        overtime_deduction_phase_out_start: Money by FilingStatus in 2025..,
        /// How much it shrinks for each full $1,000 of income over that.
        overtime_deduction_phase_out_step: Money in 2025..,
        /// The most car loan interest that can be deducted.
        car_loan_deduction_most: Money in 2025..,
        /// The income where that deduction starts to shrink.
        car_loan_deduction_phase_out_start: Money by FilingStatus in 2025..,
        /// How much it shrinks for each $1,000 of income over that, or part of it.
        car_loan_deduction_phase_out_step: Money in 2025..,
        /// Up to this taxable income, qualified dividends and capital gains aren't taxed.
        lower_rate_zero_limit: Money by FilingStatus,
        /// Up to this taxable income, they are taxed at the middle rate.
        lower_rate_middle_limit: Money by FilingStatus,
        /// The middle rate.
        lower_rate_middle_rate: Rate,
        /// The rate above the middle limit.
        lower_rate_top_rate: Rate,
        /// The part of REIT dividends that can be deducted.
        business_deduction_rate: Rate,
        /// The most foreign tax that can be credited without Form 1116.
        foreign_tax_credit_limit: Money by FilingStatus,
        /// The extra tax on an early withdrawal from a retirement plan.
        early_withdrawal_tax_rate: Rate,
        /// Medical costs count over this part of AGI.
        medical_floor_rate: Rate,
        /// The most state and local tax that can be deducted.
        state_tax_limit: Money,
        /// The income where that limit starts to shrink.
        state_tax_limit_phase_out_start: Money in 2025..,
        /// How fast it shrinks.
        state_tax_limit_phase_out_rate: Rate in 2025..,
        /// What it never shrinks below.
        state_tax_limit_floor: Money in 2025..,
        /// Interest on mortgages up to this can be deducted in full.
        mortgage_limit: Money,
        /// The same, when every mortgage started before December 16, 2017.
        older_mortgage_limit: Money,
        /// Gifts up to this part of AGI can be deducted in full.
        gifts_limit_rate: Rate,
        /// The most that gifts of things can be worth without another form.
        gifts_of_things_limit: Money,
        /// Interest or dividends over this need their own form.
        schedule_b_limit: Money,
        /// Up to this income, the shorter form for REIT dividends is used.
        form_8995_limit: Money by FilingStatus,
        /// Social Security isn't taxed until other income and half of it come to this.
        benefits_first_limit: Money by FilingStatus,
        /// How far above that the first rate goes.
        benefits_second_step: Money by FilingStatus,
        /// The part of benefits that counts as income here, and the first rate.
        benefits_first_rate: Rate,
        /// The rate after that, and the most of the benefits that can be taxed.
        benefits_second_rate: Rate,
    }
}
