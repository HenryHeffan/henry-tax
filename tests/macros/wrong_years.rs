#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, facts};

use engine::*;
use facts::w2s::{Tips, Wages};
use facts::{Income, W2s};

#[rule(fact = Income, scope = Return, years = 2023..2025, cite = "Sample")]
fn income(w2s: List<W2s, Wages>) -> Eval<Money> {
    w2s.sum(Wages)
}

fn main() {}
