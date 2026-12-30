#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, facts};

use engine::*;
use facts::w2s::{Tips, Wages};
use facts::{Income, W2s};

#[rule(fact = Income, scope = Return, years = 2023.., cite = "Sample")]
fn income(wages: In<Wages>) -> Eval<Money> {
    wages.get()
}

fn main() {}
