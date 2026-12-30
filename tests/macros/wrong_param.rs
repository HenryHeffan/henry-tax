#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, sale};

use engine::*;
use sale::Profit;

#[rule(fact = Profit, scope = Return, years = 2023.., cite = "Sample")]
fn profit(limit: Param<Profit>) -> Eval<Money> {
    limit.get()
}

fn main() {}
