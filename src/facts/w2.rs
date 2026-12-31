//! Form W-2, copied as printed.

use crate::engine::{EntityId, Money, codes, list};

codes! {
    /// The codes in box 12 of Form W-2.
    W2Code {
        A, B, C, D, E, F, G, H, J, K, L, M, N, P, Q, R, S, T, V, W, Y, Z,
        AA, BB, DD, EE, FF, GG, HH, II: 2024..,
    }
}

codes! {
    /// What an amount in box 14 is for. Employers write their own labels, so the user picks.
    Box14Kind {
        PublicPension414h, FlexibleBenefits125, DisabilityInsurance, FamilyLeaveInsurance,
        UnionDues, TipsOrOvertime, SomethingElse,
    }
}

codes! {
    /// The states and the District of Columbia.
    State {
        AL, AK, AZ, AR, CA, CO, CT, DE, DC, FL, GA, HI, ID, IL, IN, IA, KS, KY, LA, ME, MD, MA, MI, MN, MS, MO, MT, NE, NV, NH, NJ, NM, NY, NC, ND, OH, OK, OR, PA, RI, SC, SD, TN, TX, UT, VT, VA, WA, WV, WI, WY,
    }
}

codes! {
    /// The place a local tax is for, as far as our states need to know.
    TaxPlace { NewYorkCity, Yonkers, SomewhereElse }
}

list! {
    /// One Form W-2, copied as printed.
    #[ask("Have you listed every W-2?")]
    facts.w2s, belongs_to = owner {
        /// Whose W-2 it is.
        #[paper("a")]
        owner: EntityId,
        /// The employer’s identification number.
        #[paper("b")]
        employer_ein: String,
        /// The employer’s name. Only New York’s copy of the form needs it, and the address.
        #[paper("c")]
        #[ask("Box c: what is the employer’s name?")]
        employer_name: String,
        /// The employer’s street address.
        #[paper("c")]
        #[ask("Box c: what is the employer’s street address or PO box?")]
        employer_street: String,
        /// The employer’s city.
        #[paper("c")]
        #[ask("Box c: which city is that in?")]
        employer_city: String,
        /// The employer’s state, in two letters.
        #[paper("c")]
        #[ask("Box c: which state is that in, in two letters?")]
        employer_state: String,
        /// The employer’s ZIP code.
        #[paper("c")]
        #[ask("Box c: what is the ZIP code?")]
        employer_zip_code: String,
        /// Whether it is a Form W-2c.
        #[paper("Form W-2c")]
        #[ask("Is this from a corrected form, which says W-2c at the bottom?")]
        corrected: bool,
        /// Wages, tips and other compensation.
        #[paper("1")]
        wages: Money,
        /// Federal income tax withheld.
        #[paper("2")]
        federal_withheld: Money,
        /// Social Security wages.
        #[paper("3")]
        social_security_wages: Money,
        /// Social Security tax withheld.
        #[paper("4")]
        social_security_withheld: Money,
        /// Medicare wages and tips.
        #[paper("5")]
        medicare_wages: Money,
        /// Medicare tax withheld.
        #[paper("6")]
        medicare_withheld: Money,
        /// Social Security tips.
        #[paper("7")]
        social_security_tips: Money,
        /// Allocated tips.
        #[paper("8")]
        allocated_tips: Money,
        /// Dependent care benefits.
        #[paper("10")]
        dependent_care_benefits: Money,
        /// Payments from, or deferrals in, nonqualified plans.
        #[paper("11")]
        nonqualified_plans: Money,
        /// Whether the statutory employee box is checked.
        #[paper("13")]
        #[ask("Box 13: is the statutory employee box checked?")]
        statutory_employee: bool,
        /// Whether the retirement plan box is checked.
        #[paper("13")]
        #[ask("Box 13: is the retirement plan box checked?")]
        retirement_plan: bool,
        /// Whether the third-party sick pay box is checked.
        #[paper("13")]
        #[ask("Box 13: is the third-party sick pay box checked?")]
        third_party_sick_pay: bool,
        /// The tips from this job that can be deducted. No box shows only these in 2025.
        #[ask("How much did you get in qualified tips at this job?", "Start with box 7, or with what you reported to your employer if that is more. Count only tips in cash, by card or by app that customers chose to give, and your share of a tip pool, for work that IRS.gov/TippedOccupations lists. Leave out service charges that were added to the bill, tips for anything illegal, and tips you didn’t report to your employer. Enter 0 if there were none.")]
        qualified_tips: Money,
        /// The overtime pay from this job that can be deducted. No box shows only this in 2025.
        #[ask("How much qualified overtime pay did you get at this job?", "This is only the extra half in “time and a half”, and only if federal law (the FLSA) required it, usually for hours over 40 in a week. If box 14 or your employer shows this part on its own, often called the overtime premium, use that. Otherwise add up your pay for overtime hours, then divide by 3 if it was time and a half, or by 4 if it was double time. Overtime that only a contract or state law required doesn’t count. Enter 0 if there was none.")]
        qualified_overtime: Money,
        /// One amount with a code.
        #[paper("12")]
        #[ask("Have you listed every code in box 12 of this W-2?")]
        coded: {
            /// The code, which gives the amount its meaning.
            #[ask("What is the code?")]
            code: W2Code,
            /// The amount beside the code.
            #[ask("What amount is beside the code?")]
            amount: Money,
        },
        /// Something the employer chose to report.
        #[paper("14")]
        #[ask("Have you listed everything in box 14 of this W-2?")]
        other: {
            /// What it is for.
            #[ask("What is it for?")]
            kind: Box14Kind,
            /// The label the employer printed.
            #[ask("What label is printed beside it?")]
            label: String,
            /// The amount beside the label.
            #[ask("What amount is beside the label?")]
            amount: Money,
        },
        /// One state’s wages and tax.
        #[paper("15 to 17")]
        #[ask("Have you listed every state on this W-2?")]
        states: {
            /// The state.
            #[paper("15")]
            state: State,
            /// State wages, tips and other compensation.
            #[paper("16")]
            wages: Money,
            /// State income tax withheld.
            #[paper("17")]
            withheld: Money,
        },
        /// One locality’s wages and tax.
        #[paper("18 to 20")]
        #[ask("Have you listed every locality on this W-2?")]
        localities: {
            /// The place that the locality’s name stands for.
            #[ask("Which place is this local tax for?")]
            place: TaxPlace,
            /// Local wages, tips and other compensation.
            #[paper("18")]
            wages: Money,
            /// Local income tax withheld.
            #[paper("19")]
            withheld: Money,
            /// The locality’s name, as printed.
            #[paper("20")]
            name: String,
        },
    }
}
