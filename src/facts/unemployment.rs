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
        /// Unemployment compensation.
        #[paper("1")]
        compensation: Money,
        /// Federal income tax withheld.
        #[paper("4")]
        federal_withheld: Money,
        /// The state.
        #[paper("10a")]
        state: State,
        /// State income tax withheld.
        #[paper("11")]
        state_withheld: Money,
        /// Whether less than box 1 might be taxable.
        #[ask("Did you pay any unemployment back during the year, is box 1 wrong, or did you pay into the program that this came from?")]
        adjusted: bool,
    }
}
