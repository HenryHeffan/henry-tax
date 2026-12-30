#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, sale};

use engine::*;
use sale::trays::{Tips, Takings};
use sale::{Profit, Trays};

mod too_deep {
    crate::engine::list! {
        /// One thing.
        sale.things {
            /// Inside it.
            inner: {
                /// Inside that.
                innermost: {},
            },
        }
    }
}

mod no_owner {
    crate::engine::list! {
        /// One thing.
        sale.things, belongs_to = owner {
            /// Its name.
            name: String,
        }
    }
}

fn main() {}
