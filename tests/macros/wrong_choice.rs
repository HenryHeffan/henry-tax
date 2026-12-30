#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, sale};

use engine::*;
use sale::Profit;

mod one_option {
    crate::engine::choice! {
        /// Not much of a choice.
        sale.only, scope = crate::engine::Return { This }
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
        sale.which, scope = crate::engine::Return { This, This }
    }
}

mod repeated_fact {
    crate::engine::facts! {
        town, scope = crate::engine::Return {
            /// What it costs.
            fee: crate::engine::Money,
            /// The same again.
            fee: crate::engine::Money,
        }
    }
}

fn main() {}
