//! Social Security benefits, as on Form SSA-1099.

use crate::engine::{EntityId, Money, list};

list! {
    /// One Form SSA-1099, copied as printed.
    #[ask("Have you listed every SSA-1099?")]
    facts.benefit_forms, belongs_to = owner {
        /// Whose benefits they are.
        #[ask("Whose benefits are these?")]
        owner: EntityId,
        /// Net benefits, which are less than zero if more was repaid than paid.
        #[paper("5")]
        benefits: Money,
        /// Voluntary federal income tax withheld.
        #[paper("6")]
        federal_withheld: Money,
    }
}
