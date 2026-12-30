#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, sale};

use engine::*;
use sale::Profit;

codes! {
    /// The stickers.
    Sticker { G, N }
}

outcomes! {
    Sticker { G => "It only labels the tray." }
}

fn main() {}
