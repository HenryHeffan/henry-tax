#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, sale};

use engine::*;
use sale::Profit;

unsupported! {
    fact = Profit,
    years = 2023..,
    applies_if = sale::Unusual,
    otherwise = Money::ZERO,
    effect = MightOverpay,
    reason = "Not built yet.",
}

fn main() {}
