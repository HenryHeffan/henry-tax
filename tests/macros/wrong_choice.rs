#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, facts};

use engine::*;
use facts::Income;

mod one_option {
    crate::engine::choice! {
        /// Not much of a choice.
        facts.only, scope = crate::engine::Return { This }
    }
}

mod no_namespace {
    crate::engine::choice! {
        /// Which one.
        which, scope = crate::engine::Return { This, That }
    }
}

mod repeated {
    crate::engine::choice! {
        /// Which one.
        facts.which, scope = crate::engine::Return { This, This }
    }
}

mod repeated_fact {
    crate::engine::facts! {
        us, scope = crate::engine::Return {
            /// Adjusted gross income.
            agi: crate::engine::Money,
            /// The same again.
            agi: crate::engine::Money,
        }
    }
}

fn main() {}
