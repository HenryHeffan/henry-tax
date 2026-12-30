#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, sale};

use engine::*;
use sale::trays::{Tips, Takings};
use sale::{Profit, Trays};

#[rule(fact = sale::Proft, scope = Return, years = 2023.., cite = "Sample")]
fn profit(trays: List<Trays, Takings>) -> Eval<Money> {
    trays.sum(Takings)
}

fn main() {}
