#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, sale};

use engine::*;
use sale::trays::{Tips, Takings};
use sale::{Profit, Trays};

mod undescribed {
    crate::engine::facts! {
        town, scope = crate::engine::Return {
            fee: crate::engine::Money,
        }
    }
}

mod badly_named {
    crate::engine::facts! {
        town, scope = crate::engine::Return {
            /// What it costs.
            FEE: crate::engine::Money,
        }
    }
}

mod floating {
    crate::engine::facts! {
        town, scope = crate::engine::Return {
            /// What it costs.
            fee: f64,
        }
    }
}

fn main() {}
