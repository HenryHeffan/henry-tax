//! What only a Massachusetts return needs to know.

use crate::engine::{Money, Person, Return, codes, facts};

facts! {
    facts.massachusetts, scope = Return {
        /// Rent paid for a main home in Massachusetts.
        #[ask("How much rent did you pay during the year for your main home in Massachusetts?", "Enter 0 if none. Include what your spouse paid if you file jointly. Leave out a security deposit or last month’s rent paid ahead, fees to a condominium association or a co-op, separate charges such as utilities or parking, what a roommate or anyone else paid, and a place you kept while your main home was elsewhere.")]
        rent: Money,
        /// Whether someone else paid a part of it. Only matters for someone with a home office.
        #[ask("Did anyone else, such as a roommate, pay part of the rent for that home?", "Don’t count your spouse if you file jointly.")]
        shared_rent: bool,
        /// Whether things given to charity count for more than nothing. Massachusetts leaves out
        /// household goods and used clothing. Only matters if things were given.
        #[ask("Were any of the things you gave to charity something other than used clothing and household goods?")]
        gave_other_things: bool,
        /// Whether some dividends come from bonds that Massachusetts doesn’t tax. Only matters if
        /// there are dividends.
        #[ask("Did any of your dividends come from a fund that says part of them is from US government or Massachusetts bonds and isn’t taxed by Massachusetts?", "Treasury bills and notes count as bonds. Many money market funds hold them.")]
        has_bond_fund_dividends: bool,
        /// How much of the dividends that is. Only matters if there are some.
        #[ask("How much of the dividends in box 1a of your 1099-DIVs is from US government or Massachusetts bonds and isn’t taxed by Massachusetts?", "Your fund or broker gives a percentage for each fund, often in a tax guide on its website. Multiply box 1a by it, and add up the funds. Include your spouse’s if you file jointly.")]
        bond_fund_dividends: Money,
        /// Whether there are Massachusetts deductions that we can’t handle.
        #[ask("Do you want to take any other Massachusetts deduction?", "They are for more than $150 of commuting (E-ZPass tolls, transit fares or a bicycle), college tuition, interest on an undergraduate student loan that your federal return doesn’t deduct, money put into a Massachusetts 529 plan, fees to an adoption agency, gambling losses, student loan payments that your employer made and that were taxed, costs of donating an organ, income taxed in an earlier year that you had to pay back, pay for an injury as a police officer or firefighter, or anything else on Massachusetts Schedule Y.")]
        has_other_deductions: bool,
        /// Whether there are Massachusetts credits that we can’t handle.
        #[ask("Do you want to claim a Massachusetts credit?", "Leave out the credit for another state’s tax on your pay when a W-2 shows that state, because we work that out. Examples are for a spouse who can’t look after themselves, another state’s tax on anything else, tax paid to Canada, removing lead paint, fixing a septic system, or solar or wind energy.")]
        has_other_credits: bool,
        /// Whether the credit for housing costs might apply. Only matters if someone is 65 or older.
        #[ask("Did your housing costs come to more than a tenth of your income?", "Compare your property tax plus half of your water and sewer bills, or a quarter of your rent if you had no rent subsidy, with your income after your Massachusetts exemptions, counting Social Security and pensions that aren’t taxed.")]
        has_high_housing_costs: bool,
        /// Whether sales or use tax is due.
        #[ask("Did you buy anything for use in Massachusetts without paying sales tax?", "Count things bought online or in another state that Massachusetts would have taxed.")]
        owes_use_tax: bool,
        /// Whether a broker reported digital assets. The form for 2025 counts that by itself, and
        /// anything else about digital assets already stops the federal return.
        #[ask("Did anyone send you a Form 1099-DA, for digital assets?")]
        got_digital_asset_form: bool,
        /// Whether anyone filing has a minor child who lives elsewhere. Only the form asks, once for both
        /// spouses.
        #[ask("Do you have a minor child who doesn’t live with you?", "It counts if your spouse does and you file jointly. Don’t count a child if your parental rights were ended.")]
        has_noncustodial_parent: bool,
        /// Whether they paid for most of the home of their own family, even if they share it with another one.
        /// Only matters for someone who would get the family credit, and who didn’t pay for most of the
        /// whole home.
        // Massachusetts General Laws, chapter 62, section 6(x); 26 CFR 1.21-1(h).
        #[ask("Did you pay more than half of what it cost to house and feed yourself and the children and other dependents who live with you?", "Include what your spouse paid if you file jointly. If you share the home with another family, such as your parents, count only your own family’s part of the rent or mortgage interest, property tax, insurance on the home, repairs, utilities and food eaten at home. What others paid for that part doesn’t count as paid by you.")]
        kept_up_own_household: bool,
        /// Whether a dependent died during the year. Only matters for someone who would get the family credit.
        // mass.gov, Massachusetts Child and Family Tax Credit, Qualifying Individuals.
        #[ask("Did anyone you list as a dependent die this year?", "We’re sorry to ask. Massachusetts isn’t clear about its family credit when that happened.")]
        dependent_died: bool,
        /// Whether Massachusetts counts a business differently from the federal return, in a way that we
        /// can’t handle. Only matters for someone who works for themselves.
        // Form 1 Instructions, line 49 and Schedule C: Small Business Energy Exemption, Interest and
        // Dividend Income, and lines 26 and 30. IRS Rev. Proc. 2025-28, for software, costs left from
        // earlier years, and small businesses that use the rule of 2025 from 2022 on. Notice
        // 2023-63, section 6.04, for contractors.
        #[ask("Does any of these apply to any business of yours?", "Say yes if you or your spouse: paid into Massachusetts Paid Family and Medical Leave for it, or had that taken out by a client; counted interest or dividends in what it was paid; claimed the small business exemption from sales tax on energy or heating fuel; want the state’s 10% deduction for renovating a building that it designated as abandoned; or deducted costs of research, even from an earlier year, or of creating or improving your own product, app or software, even if you paid someone else to develop it. Ready-made software and subscriptions don’t count, and neither does work for clients who own the result and pay you whether or not it succeeds.")]
        has_unusual_business: bool,
        /// Last year’s refund that was applied to this year. Only matters if anything was paid directly.
        #[ask("How much of last year’s Massachusetts refund did you apply to this year’s tax, instead of getting it?", "Enter 0 if none.")]
        refund_applied: Money,
        /// Estimated tax paid for the year. Only matters if anything was paid directly.
        #[ask("How much estimated Massachusetts income tax did you pay for this year?", "Enter 0 if none. Include what your spouse paid if you file jointly, and a payment made the next January, but not a refund that you applied.")]
        estimated_payments: Money,
        /// What was paid when asking for more time to file. Only matters if anything was paid directly.
        #[ask("How much did you pay Massachusetts for more time to file this return?", "Enter 0 if none. Include what your spouse paid if you file jointly.")]
        extension_payment: Money,
    }
}

facts! {
    facts.massachusetts_person, scope = Person {
        /// The health insurance they had.
        #[ask("What health insurance did you have for the whole year that met Massachusetts’s standard?", "Your Form MA 1099-HC says so with “Full-year minimum creditable coverage”.")]
        health_insurance: HealthInsurance,
        /// The insurer, or the program. Only matters for some kinds.
        #[ask("What is the name of your health insurance company, or of the program?", "Copy box 1 of Form MA 1099-HC, in 36 characters or fewer.")]
        insurer: String,
        /// Its federal identification number. Only the form for 2023 asks for it.
        #[ask("What is your insurance company’s federal identification number?", "Copy box 2 of Form MA 1099-HC.")]
        insurer_id: String,
        /// Their number with it.
        #[ask("What is your subscriber number?", "It is on Form MA 1099-HC, or use the identification number on your insurance card.")]
        subscriber_number: String,
        /// The other insurer, for someone who changed.
        #[ask("What is the name of the other insurance company?", "Copy box 1 of its Form MA 1099-HC, in 17 characters or fewer.")]
        second_insurer: String,
        /// Its federal identification number. Only the form for 2023 asks for it.
        #[ask("What is the other insurance company’s federal identification number?", "Copy box 2 of its Form MA 1099-HC.")]
        second_insurer_id: String,
        /// Their number with it.
        #[ask("What is your subscriber number with the other insurance company?")]
        second_subscriber_number: String,
        /// Whether $1 of what the state collects goes to election campaigns.
        #[ask("Do you want $1 to go to the State Election Campaign Fund?", "It doesn’t change your tax or refund.")]
        gives_to_campaign_fund: bool,
        /// Whether the state should tell its office for veterans about them.
        #[ask("Are you a veteran of active service in Operation Enduring Freedom, Iraqi Freedom, Noble Eagle or Sinai Peninsula, who was discharged under honorable conditions and lived in Massachusetts for the six months before you joined?")]
        recent_veteran: bool,
        /// Whether they have a new legal name.
        #[ask("Did you legally change your name since your last Massachusetts tax return?")]
        changed_name: bool,
    }
}

codes! {
    /// Kinds of health insurance, one of which someone had all year.
    HealthInsurance {
        Private,
        TwoPrivate,
        MassHealth,
        Medicare,
        Military,
        OtherProgram,
        Several,
        NotAllYear,
    }
}
