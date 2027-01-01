//! Massachusetts rules. May read federal facts.
//!
//! So far this covers single people, couples filing jointly and heads of household, with their own
//! children, who lived in Massachusetts and had health insurance all year. `detect` notices everything else, and `gaps` stops the return for it.
//!
//! Wages, pensions and interest from Massachusetts banks are one kind of income. Other interest and
//! dividends are another, and long-term gains a third. All are taxed at the same rate, but
//! deductions only lower the first, and only exemptions that it doesn't use up lower the others.

mod business;
mod deductions;
mod dependents;
mod detect;
mod gaps;
mod income;
mod insurance;
mod numbers;
mod other_jurisdictions;
mod paperwork;
mod payments;
mod residency;
mod tax;

use crate::engine::{Dependent, Module, Money, Person, Return, facts};
use crate::facts::{
    Businesses, DividendForms, InterestForms, OtherStates, UnemploymentForms, W2s, retirement_forms,
};

facts! {
    ma, scope = Return {
        /// Wages, with what public employees paid into a pension.
        wages: Money,
        /// Pensions that Massachusetts taxes.
        pensions: Money,
        /// Interest from Massachusetts banks.
        bank_interest: Money,
        /// How much of it isn't taxed. Only in 2023.
        bank_interest_exemption: Money,
        /// What is left of it after that.
        taxed_bank_interest: Money,
        /// Money from IRAs.
        ira_distributions: Money,
        /// Wages, pensions, unemployment and interest from Massachusetts banks.
        income: Money,
        /// Profit from businesses.
        business_income: Money,
        /// All interest and dividends, from every payer.
        all_interest_and_dividends: Money,
        /// Interest on US government bonds, which Massachusetts doesn't tax.
        us_bond_interest: Money,
        /// The part of dividends from funds that comes from bonds that Massachusetts doesn't tax.
        bond_fund_dividends: Money,
        /// Both of those.
        exempt_bond_income: Money,
        /// Interest and dividends, without US bonds and Massachusetts banks.
        interest_and_dividends: Money,
        /// Rent paid for a main home in Massachusetts.
        rent: Money,
        /// The part of the rent that can be deducted.
        rent_deduction: Money,
        /// Gifts to charity that Massachusetts counts.
        charitable_gifts: Money,
        /// Gifts, student loan interest and penalties for taking savings out early.
        other_deductions: Money,
        /// Everything that is deducted from income.
        total_deductions: Money,
        /// Income after deductions, before any exemption.
        income_after_deductions: Money,
        /// The exemption that everybody gets.
        personal_exemption: Money,
        /// How many dependents are on the return.
        dependents: u32,
        /// The exemption for them.
        dependent_exemption: Money,
        /// How many people on the return are 65 or older.
        people_over_65: u32,
        /// The exemption for them.
        senior_exemption: Money,
        /// How many people on the return are blind.
        blind_people: u32,
        /// The exemption for them.
        blind_exemption: Money,
        /// The exemption for medical costs.
        medical_exemption: Money,
        /// Every exemption.
        total_exemptions: Money,
        /// Income after deductions and exemptions.
        income_after_exemptions: Money,
        /// Exemptions that income didn't use up, and that lower interest and dividends.
        exemptions_on_interest: Money,
        /// Exemptions that neither used up, and that lower capital gains.
        exemptions_on_gains: Money,
        /// Pensions that Massachusetts leaves out, because of which government paid them.
        exempt_pensions: Money,
        /// Whether there are any such exemptions.
        uses_excess_exemptions: bool,
        /// Interest and dividends after exemptions.
        taxed_interest_and_dividends: Money,
        /// Long-term capital gains after exemptions.
        taxed_gains: Money,
        /// Everything that is taxed, apart from capital gains.
        taxable_income: Money,
        /// The tax on it.
        income_tax: Money,
        /// The tax on capital gains.
        gains_tax: Money,
        /// Massachusetts adjusted gross income.
        agi: Money,
        /// Whether income is so low that there is no tax.
        no_tax_status: bool,
        /// All income tax, before credits.
        tax_before_credits: Money,
        /// The credit for income a little over the limit for no tax.
        limited_income_credit: Money,
        /// The credit for tax that another state charged.
        other_jurisdiction_credit: Money,
        /// Income tax, after credits.
        tax_after_credits: Money,
        /// Income tax, use tax and the penalty for having no health insurance.
        total_tax: Money,
        /// Massachusetts tax withheld on W-2s.
        wages_withheld: Money,
        /// Massachusetts tax withheld on 1099s.
        other_withheld: Money,
        /// All of it.
        total_withheld: Money,
        /// Last year's refund that was applied to this year.
        refund_applied: Money,
        /// Estimated tax payments.
        estimated_payments: Money,
        /// What was paid for more time to file.
        extension_payment: Money,
        /// The earned income credit.
        earned_income_credit: Money,
        /// Whether a head of household let the other parent claim one of their children.
        released_a_child: bool,
        /// Whether they paid for most of the home of their own family.
        keeps_household: bool,
        /// How many dependents count for the family credit.
        family_credit_people: u32,
        /// The child and family tax credit.
        family_credit: Money,
        /// Credits that are paid out even when there is no tax.
        total_refundable_credits: Money,
        /// Total payments.
        total_payments: Money,
        /// The amount overpaid, all of which is refunded.
        refund: Money,
        /// The amount owed, before any interest or penalty.
        amount_owed: Money,
        /// How many people are on the return, with the dependents.
        family_size: u32,
        /// How many dollars go to election campaigns, one for each person who wants that.
        campaign_fund_gifts: u32,
    }
}

facts! {
    ma.dependent, scope = Dependent {
        /// Whether they count for the child and family tax credit.
        counts_for_family_credit: bool,
        /// Whether they only count because the other parent signed Form 8332.
        counts_by_release: bool,
        /// Whether they are 13 or older and can't care for themselves.
        counts_as_disabled: bool,
        /// Whether they count for the earned income credit on this return.
        counts_for_earned_income_credit: bool,
        /// Whether Schedule DI lists them.
        on_schedule_di: bool,
    }
}

facts! {
    ma.person, scope = Person {
        /// Whether they were a Massachusetts resident for all of the year.
        full_year_resident: bool,
        /// What they paid into Social Security, Medicare and a public pension, up to the limit.
        retirement_contributions: Money,
        /// Whether they were 65 before the year ended.
        is_over_65: bool,
        /// Whether they paid too much for family and medical leave.
        overpaid_family_leave: bool,
        /// Whether they had insurance from a private company.
        has_private_insurance: bool,
        /// Whether they had insurance all year that meets the state's standard.
        insured_all_year: bool,
        /// Who insured them, if the form asks. Empty for the kinds that it doesn't ask about.
        insurer: String,
        /// The insurer's federal identification number.
        insurer_id: String,
        /// Their number with the insurer.
        subscriber_number: String,
        /// The other insurer. Empty for someone who had only one.
        second_insurer: String,
        /// The other insurer's federal identification number.
        second_insurer_id: String,
        /// Their number with the other insurer.
        second_subscriber_number: String,
    }
}

facts! {
    ma.own_business, scope = Businesses {
        /// Commissions, fees and contract labor.
        commissions_and_labor: Money,
        /// Rent for equipment and everything else.
        all_rent: Money,
        /// The part of the rent for a home that is for an office in it.
        office_rent: Money,
    }
}

facts! {
    ma.w2, scope = W2s {
        /// Whether other states taxed more pay on a W-2 than the federal return does.
        more_taxed_elsewhere: bool,
        /// Whether the other states that took tax from a W-2 taxed more pay together than that.
        taxed_twice: bool,
        /// Whether its Massachusetts wages are something other than its federal wages and what was
        /// paid into a public pension.
        unclear_wages: bool,
    }
}

facts! {
    ma.retirement_form_state, scope = retirement_forms::States {
        /// One state's tax withheld, in whole dollars.
        withheld: Money,
    }
}

facts! {
    // What the list of taxes withheld shows about one form. Empty and zero when it isn't on it.
    ma.unemployment_form, scope = UnemploymentForms {
        /// Who paid it.
        payer: String,
        /// The payer's federal identification number.
        payer_id: String,
        /// Massachusetts tax withheld, in whole dollars.
        withheld: Money,
    }
}

facts! {
    // What the list of taxes withheld shows about one form. Empty and zero when it isn't on it.
    ma.interest_form, scope = InterestForms {
        /// Who paid it.
        payer: String,
        /// The payer's federal identification number.
        payer_id: String,
        /// Massachusetts tax withheld, in whole dollars.
        withheld: Money,
    }
}

facts! {
    // What the list of taxes withheld shows about one form. Empty and zero when it isn't on it.
    ma.dividend_form, scope = DividendForms {
        /// Who paid it.
        payer: String,
        /// The payer's federal identification number.
        payer_id: String,
        /// Massachusetts tax withheld, in whole dollars.
        withheld: Money,
    }
}

facts! {
    // How the credit for tax that other states charged on pay is worked out.
    ma.other_states, scope = Return {
        /// Whether another state charged tax on pay.
        is_taxed: bool,
        /// Whether the credit for that needs more than we can work out.
        is_unusual: bool,
        /// Whether two of them taxed the same pay, or are the same state.
        overlap: bool,
        /// The pay that all of them taxed.
        income: Money,
        /// The tax that all of them charged, before credits.
        tax: Money,
        /// The part of Massachusetts tax for the income that they taxed, which is the most that the
        /// credit can be.
        limit: Money,
        /// All wages and other income of that kind, with bank interest that isn't taxed.
        all_income: Money,
        /// Massachusetts tax on wages and other income of that kind, after the limited income credit.
        tax_on_income: Money,
    }
}

facts! {
    // One of them.
    ma.other_state, scope = OtherStates {
        /// The pay that it taxed.
        income: Money,
        /// The tax that it charged, before credits.
        tax: Money,
    }
}

facts! {
    // Which other forms the return has.
    ma.needs, scope = Return {
        /// For dependents.
        schedule_di: bool,
        /// For interest, dividends and capital gains.
        schedule_b: bool,
        /// For long-term capital gains.
        schedule_d: bool,
        /// For money from an IRA.
        schedule_x: bool,
        /// For other deductions.
        schedule_y: bool,
        /// For tax that another state charged.
        schedule_ojc: bool,
        /// For tax withheld on 1099s.
        schedule_62_wh: bool,
    }
}

facts! {
    ma.found, scope = Return {
        /// Whether there are more dependents than Schedule DI has room for.
        many_dependents: bool,
        /// Whether a dependent is disabled, but can care for themselves.
        unclear_disability: bool,
        /// Whether a child might count for the family credit of a parent who lets the other claim them.
        released_child: bool,
        /// Whether anyone lived outside Massachusetts at any time.
        not_resident_all_year: bool,
        /// Whether a form is from another state, and the credit for its tax isn't simple.
        other_state: bool,
        /// Whether we can't explain the Massachusetts wages on a W-2.
        unclear_wages: bool,
        /// Whether Massachusetts may already have taxed some retirement money.
        unclear_retirement: bool,
        /// Whether there is interest that only the federal return leaves out.
        tax_exempt_interest: bool,
        /// Whether some dividends may come from bonds that Massachusetts doesn't tax.
        bond_fund_dividends: bool,
        /// Whether more dividends are said to come from bonds than there are.
        bond_dividends_over_total: bool,
        /// Whether someone turned 65 on the day after the year.
        unclear_age: bool,
        /// Whether it matters that a part of a rented home is an office.
        unclear_rent: bool,
        /// Whether anyone was under 18 at any time.
        young_filer: bool,
        /// Whether anyone was without the right health insurance at any time.
        not_insured_all_year: bool,
        /// Whether anyone had more than one kind of health insurance.
        mixed_insurance: bool,
        /// Whether anyone paid too much for family and medical leave.
        overpaid_family_leave: bool,
        /// Whether things given to charity may count.
        gave_other_things: bool,
        /// Whether the surtax applies.
        surtax: bool,
        /// Whether the credit for high housing costs may apply.
        senior_credit: bool,
    }
}

facts! {
    // Each is always false. When it can't be, the return stops.
    ma.unhandled, scope = Return {
        /// A business that Massachusetts counts differently.
        unusual_business: bool,
        /// Sales of investments, or losses from earlier years.
        sales: bool,
        /// More dependents than the form has room for.
        many_dependents: bool,
        /// A disabled dependent who can care for themselves.
        unclear_disability: bool,
        /// A dependent who died during the year, for the family credit.
        dependent_died: bool,
        /// A child whom one parent lets the other claim, for the family credit.
        released_child: bool,
        /// Someone who wasn't a resident all year.
        not_resident_all_year: bool,
        /// Income from another state.
        other_state: bool,
        /// Massachusetts wages that we can't explain.
        unclear_wages: bool,
        /// Retirement money that may already have been taxed.
        unclear_retirement: bool,
        /// Interest that only the federal return leaves out.
        tax_exempt_interest: bool,
        /// More dividends from bonds than there are dividends.
        bond_fund_dividends: bool,
        /// Someone who turned 65 on the day after the year.
        unclear_age: bool,
        /// Rent for a home with an office in it.
        unclear_rent: bool,
        /// Someone who was under 18.
        young_filer: bool,
        /// The penalty for having no health insurance.
        not_insured_all_year: bool,
        /// More than one kind of health insurance.
        mixed_insurance: bool,
        /// The credit for paying too much for family and medical leave.
        overpaid_family_leave: bool,
        /// Gifts of things that count.
        gave_other_things: bool,
        /// The surtax on high incomes.
        surtax: bool,
        /// The credit for older people with high housing costs.
        senior_credit: bool,
        /// Other deductions.
        other_deductions: bool,
        /// Other credits.
        other_credits: bool,
        /// Sales and use tax.
        use_tax: bool,
    }
}

pub const MODULE: Module = Module {
    facts: &[
        FACTS,
        person::FACTS,
        dependent::FACTS,
        own_business::FACTS,
        w2::FACTS,
        retirement_form_state::FACTS,
        unemployment_form::FACTS,
        interest_form::FACTS,
        dividend_form::FACTS,
        other_states::FACTS,
        other_state::FACTS,
        needs::FACTS,
        found::FACTS,
        unhandled::FACTS,
    ],
    rules: &[
        residency::RULES,
        income::RULES,
        business::RULES,
        deductions::RULES,
        dependents::RULES,
        tax::RULES,
        other_jurisdictions::RULES,
        payments::RULES,
        paperwork::RULES,
        insurance::RULES,
        detect::RULES,
        gaps::RULES,
    ],
    params: &[numbers::PARAMS],
    outcomes: &[
        detect::STATE_OUTCOMES,
        detect::BOX14_KIND_OUTCOMES,
        detect::HEALTH_INSURANCE_OUTCOMES,
        income::MASSACHUSETTS_SOURCE_OUTCOMES,
    ],
    ..Module::EMPTY
};

#[cfg(test)]
mod tests;
