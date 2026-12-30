#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, facts};

use engine::*;
use facts::w2s::{Tips, Wages};
use facts::{Income, W2s};

mod undescribed {
    crate::engine::facts! {
        us, scope = crate::engine::Return {
            agi: crate::engine::Money,
        }
    }
}

mod badly_named {
    crate::engine::facts! {
        us, scope = crate::engine::Return {
            /// Adjusted gross income.
            AGI: crate::engine::Money,
        }
    }
}

mod floating {
    crate::engine::facts! {
        us, scope = crate::engine::Return {
            /// Adjusted gross income.
            agi: f64,
        }
    }
}

fn main() {}
