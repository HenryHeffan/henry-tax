#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, sale};

use engine::*;
use sale::Profit;

params! {
    town, from = "params/town", years = 2025..=2025 {
        /// A limit.
        limit: f64,
    }
}

fn main() {}
