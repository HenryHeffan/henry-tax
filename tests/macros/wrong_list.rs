#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, facts};

use engine::*;
use facts::w2s::{Tips, Wages};
use facts::{Income, W2s};

mod too_deep {
    crate::engine::list! {
        /// One thing.
        facts.things {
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
        facts.things, belongs_to = owner {
            /// Its name.
            name: String,
        }
    }
}

fn main() {}
