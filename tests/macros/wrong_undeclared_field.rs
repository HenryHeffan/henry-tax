#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, facts};

use engine::*;
use facts::w2s::{Owner, Tips, Wages};
use facts::{Income, W2s};

#[rule(fact = Income, scope = Return, years = 2023.., cite = "Sample")]
fn income(w2s: List<W2s, (Owner, Wages)>) -> Eval<Money> {
    w2s.sum(Tips)
}

fn main() {}
