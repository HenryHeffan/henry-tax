// The engine is private, so these tests build it again from its source.
#![allow(dead_code, unused_imports, unused_macros)]

#[path = "../../src/engine/mod.rs"]
pub mod engine;

pub mod facts {
    use crate::engine::{Dependent, EntityId, Money, Return, facts, list};

    facts! {
        facts, scope = Return {
            /// Total income.
            income: Money,
            /// Whether something unusual happened.
            unusual: bool,
        }
    }

    facts! {
        facts.dependent, scope = Dependent {
            /// Money they earned.
            earned: Money,
        }
    }

    list! {
        /// One Form W-2.
        facts.w2s, belongs_to = owner {
            /// Whose it is.
            owner: EntityId,
            /// Wages.
            wages: Money,
            /// Tips.
            tips: Money,
        }
    }
}
