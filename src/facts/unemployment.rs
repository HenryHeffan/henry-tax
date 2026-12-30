//! Unemployment compensation, as on Form 1099-G.

use super::State;
use crate::engine::{EntityId, Money, list};

list! {
    /// One Form 1099-G that shows unemployment compensation, copied as printed.
    #[ask("Have you listed every 1099-G for unemployment?")]
    facts.unemployment_forms, belongs_to = owner {
        /// Who was paid.
        #[ask("Who was paid?")]
        owner: EntityId,
        /// Who paid it. Only Massachusetts needs it.
        #[ask("Who is the payer, at the top left of the form?")]
        payer: String,
        /// The payer's federal identification number. Only Massachusetts needs it.
        #[ask("What is the payer's TIN, on the left of the form?")]
        payer_id: String,
        /// Unemployment compensation.
        #[paper("1")]
        compensation: Money,
        /// Federal income tax withheld.
        #[paper("4")]
        federal_withheld: Money,
        /// The state that paid it.
        // Box 10a can be blank when nothing was withheld, so this isn't copied from it.
        #[ask("Which state paid it?")]
        state: State,
        /// State income tax withheld.
        #[paper("11")]
        state_withheld: Money,
        /// Whether less than box 1 might be taxable.
        #[ask("Did you pay any unemployment back during the year, is box 1 wrong, or did you pay into the program that this came from?")]
        adjusted: bool,
        /// Whether it is taxed in another way, or has other income on it.
        #[ask("Is this for railroad unemployment or paid family leave, or is there an amount in box 5, 6, 7 or 9?")]
        special: bool,
    }
}
