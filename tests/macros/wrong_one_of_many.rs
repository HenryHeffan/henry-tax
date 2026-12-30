#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, sale};

use engine::*;
use sale::trays::{Tips, Takings};
use sale::{Profit, Trays};

#[rule(fact = Profit, scope = Return, years = 2023.., cite = "Sample")]
fn profit(takings: In<Takings>) -> Eval<Money> {
    takings.get()
}

fn main() {}
