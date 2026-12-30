#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, sale};

use engine::*;
use sale::Profit;

mod town {
    crate::engine::facts! {
        town, scope = crate::engine::Return {
            /// What it costs.
            #[ask("Tell us the fee")]
            fee: crate::engine::Money,
        }
    }
}

codes! {
    /// The stickers.
    #[ask("Which one?")]
    Sticker { G, N }
}

fn main() {}
