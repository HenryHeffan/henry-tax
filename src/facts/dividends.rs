//! Dividends from stock and funds, as on Form 1099-DIV.

use super::State;
use crate::engine::{EntityId, Money, list};

list! {
    /// Dividends from one payer. Use one for each Form 1099-DIV.
    #[ask("Have you listed all your dividends, including any without a form?")]
    facts.dividend_forms, belongs_to = owner {
        /// Whose dividends they are.
        #[ask("Whose dividends are these?")]
        owner: EntityId,
        /// Who paid them.
        #[ask("Who paid these dividends?")]
        payer: String,
        /// Total ordinary dividends.
        #[paper("1a")]
        ordinary: Money,
        /// Qualified dividends, which are part of box 1a.
        #[paper("1b")]
        qualified: Money,
        /// Total capital gain distributions.
        #[paper("2a")]
        capital_gain: Money,
        /// Unrecaptured section 1250 gain.
        #[paper("2b")]
        section_1250_gain: Money,
        /// Section 1202 gain.
        #[paper("2c")]
        section_1202_gain: Money,
        /// Collectibles (28%) gain.
        #[paper("2d")]
        collectibles_gain: Money,
        /// Nondividend distributions.
        #[paper("3")]
        nondividend: Money,
        /// Federal income tax withheld.
        #[paper("4")]
        federal_withheld: Money,
        /// Section 199A dividends, which are part of box 1a.
        #[paper("5")]
        section_199a: Money,
        /// Investment expenses.
        #[paper("6")]
        investment_expenses: Money,
        /// Foreign tax paid.
        #[paper("7")]
        foreign_tax: Money,
        /// Cash liquidation distributions.
        #[paper("9")]
        cash_liquidation: Money,
        /// Noncash liquidation distributions.
        #[paper("10")]
        noncash_liquidation: Money,
        /// Exempt-interest dividends.
        #[paper("12")]
        exempt_interest: Money,
        /// Specified private activity bond interest dividends.
        #[paper("13")]
        private_activity: Money,
        /// State tax withheld, for every state on the form.
        #[paper("16")]
        state_withheld: Money,
        /// The state that it was withheld for. Only matters if there is some.
        #[ask("Which state was this tax withheld for, in box 14?", "If the form shows two states, choose the one that isn’t Massachusetts. We can’t finish a Massachusetts return with another state’s tax yet.")]
        withheld_state: State,
        /// The payer’s federal identification number. Only Massachusetts needs it, if tax was withheld.
        #[ask("What is the payer’s TIN, on the left of the form?")]
        payer_id: String,
    }
}
