#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, sale};

use engine::*;
use sale::trays::{Tips, Takings};
use sale::{Profit, Trays};

unsupported! {
    fact = Profit,
    years = 2023..,
    otherwise = Money::ZERO,
    effect = MayOverpay,
    reason = "Not built yet.",
}

fn main() {}
