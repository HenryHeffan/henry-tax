#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, facts};

use engine::*;
use facts::Income;

unsupported! {
    fact = Income,
    years = 2023..,
    applies_if = facts::Unusual,
    otherwise = Money::ZERO,
    effect = MightOverpay,
    reason = "Not built yet.",
}

fn main() {}
