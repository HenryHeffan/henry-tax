//! How a return is filed, who is on it, and what else is going on.

use crate::engine::{Date, Person, Return, choice, facts};

choice! {
    /// How the return is filed.
    #[ask("What is your filing status?")]
    facts.filing_status, scope = Return {
        Single, MarriedJoint, MarriedSeparate, HeadOfHousehold, SurvivingSpouse,
    }
}

facts! {
    facts, scope = Return {
        /// Whether anyone might be a dependent on this return.
        #[ask("Do you support a child or anyone else who might be your dependent?")]
        has_dependents: bool,
        /// Whether there is income other than wages on a W-2 and interest.
        #[ask("Did you have any other income, such as dividends, sales of stock or crypto, self-employment, tips or wages not on a W-2, retirement or Social Security payments, unemployment, rent, prizes, or a state tax refund after itemizing?")]
        has_other_income: bool,
        /// Whether there are adjustments to income.
        #[ask("Do you want to deduct student loan interest, IRA or HSA contributions, teacher expenses, or anything else that adjusts income?")]
        has_adjustments: bool,
        /// Whether to itemize deductions on any return.
        #[ask("Do you want to itemize deductions, on your federal or state return, instead of taking the standard deduction?")]
        itemizes: bool,
        /// Whether any of the deductions that started in 2025 might apply.
        #[ask("Did you get tips or overtime pay, or pay interest on a loan for a new car?")]
        has_tips_overtime_or_car_loan: bool,
        /// Whether there are credits to claim.
        #[ask("Do you want to claim any tax credit, such as for education, retirement savings, clean energy, a vehicle, dependent care or foreign tax?")]
        has_other_credits: bool,
        /// Whether anyone had health insurance from a Marketplace.
        #[ask("Did anyone have health insurance through HealthCare.gov or a state Marketplace?")]
        had_marketplace_insurance: bool,
        /// Whether other federal taxes might be due.
        #[ask("Might you owe any other federal tax, such as for a household employee, an early retirement withdrawal, or repaying a credit?")]
        owes_other_taxes: bool,
        /// Whether anything was paid other than through withholding.
        #[ask("Did you make estimated tax payments, pay with an extension, or apply last year's refund to this year, for federal or state tax?")]
        made_other_payments: bool,
        /// Whether anyone had money or a trust abroad.
        #[ask("Did you have a bank or investment account in another country, or any dealings with a foreign trust?")]
        has_foreign_accounts: bool,
    }
}

facts! {
    facts.person, scope = Person {
        /// The date of birth.
        #[ask("When were you born?")]
        birth_date: Date,
        /// Whether they are blind, as the tax rules define it.
        #[ask("Were you legally blind at the end of the year?")]
        blind: bool,
        /// Whether someone else can claim them as a dependent, even if nobody does.
        #[ask("Can someone else, such as a parent, claim you as a dependent?")]
        can_be_claimed: bool,
        /// Whether they were a nonresident for US tax at any time in the year.
        #[ask("Were you a nonresident alien for US tax at any time in the year?")]
        nonresident_alien: bool,
    }
}
