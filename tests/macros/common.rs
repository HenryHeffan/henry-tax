// The engine is private, so these tests build it again from its source.
#![allow(dead_code, unused_imports, unused_macros)]

#[path = "../../src/engine/mod.rs"]
pub mod engine;

pub mod sale {
    use crate::engine::{Dependent, EntityId, Money, Return, facts, list};

    facts! {
        sale, scope = Return {
            /// What is left at the end.
            profit: Money,
            /// Whether something unusual happened.
            unusual: bool,
        }
    }

    facts! {
        sale.helper, scope = Dependent {
            /// Money they earned.
            earned: Money,
        }
    }

    list! {
        /// One tray.
        sale.trays, belongs_to = owner {
            /// Whose it is.
            owner: EntityId,
            /// What it sold for.
            takings: Money,
            /// Tips.
            tips: Money,
        }
    }
}
