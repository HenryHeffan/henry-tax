#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, facts};

use engine::*;
use facts::w2s::{Tips, Wages};
use facts::{Income, W2s};

unsupported! {
    fact = Income,
    years = 2023..,
    otherwise = Money::ZERO,
    effect = MayOverpay,
    reason = "Not built yet.",
}

fn main() {}
