//! Interest from banks and bonds, as on Form 1099-INT.

use super::State;
use crate::engine::{EntityId, Money, list};

list! {
    /// Interest from one payer. Use one for each Form 1099-INT, and for interest without a form.
    #[ask("Have you listed all your interest, including any without a form?")]
    facts.interest_forms, belongs_to = owner {
        /// Whose interest it is.
        #[ask("Whose interest is this?")]
        owner: EntityId,
        /// Who paid it.
        #[ask("Who paid this interest?")]
        payer: String,
        /// Interest income.
        #[paper("1")]
        interest: Money,
        /// Penalty for taking money out early.
        #[paper("2")]
        early_withdrawal_penalty: Money,
        /// Interest on US savings bonds and Treasury obligations.
        #[paper("3")]
        us_bond_interest: Money,
        /// Federal income tax withheld.
        #[paper("4")]
        federal_withheld: Money,
        /// Investment expenses.
        #[paper("5")]
        investment_expenses: Money,
        /// Foreign tax paid.
        #[paper("6")]
        foreign_tax: Money,
        /// Tax-exempt interest.
        #[paper("8")]
        tax_exempt_interest: Money,
        /// Interest on specified private activity bonds.
        #[paper("9")]
        private_activity_interest: Money,
        /// Market discount.
        #[paper("10")]
        market_discount: Money,
        /// Bond premium.
        #[paper("11")]
        bond_premium: Money,
        /// Bond premium on Treasury obligations.
        #[paper("12")]
        treasury_bond_premium: Money,
        /// Bond premium on tax-exempt bonds.
        #[paper("13")]
        tax_exempt_bond_premium: Money,
        /// State tax withheld, for every state on the form.
        #[paper("17")]
        state_withheld: Money,
        /// The state that it was withheld for. Only matters if there is some.
        #[ask("Which state was this tax withheld for, in box 15?", "If the form shows two states, choose the one that isn’t Massachusetts. We can’t finish a Massachusetts return with another state’s tax yet.")]
        withheld_state: State,
        /// The payer’s federal identification number. Only Massachusetts needs it, if tax was withheld.
        #[ask("What is the payer’s TIN, on the left of the form?")]
        payer_id: String,
        /// Whether box 1 is from an account at a Massachusetts bank. Only Massachusetts needs it.
        #[ask("Is the interest in box 1 from a savings or checking account, savings shares, a CD or another deposit account at a bank or credit union in Massachusetts?")]
        massachusetts_bank: bool,
    }
}
