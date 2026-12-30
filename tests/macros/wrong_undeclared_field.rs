#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, sale};

use engine::*;
use sale::trays::{Owner, Tips, Takings};
use sale::{Profit, Trays};

#[rule(fact = Profit, scope = Return, years = 2023.., cite = "Sample")]
fn profit(trays: List<Trays, (Owner, Takings)>) -> Eval<Money> {
    trays.sum(Tips)
}

fn main() {}
