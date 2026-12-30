#![allow(unused_imports)]

#[path = "common.rs"]
mod common;
pub use common::{engine, sale};

use engine::*;
use sale::trays::{Tips, Takings};
use sale::{Profit, Trays};

#[rule(fact = Profit, scope = Return, years = 2023.., cite = "Sample")]
fn profit(trays: List<Trays, Takings>) -> Eval<Money> {
    trays.sum(Takings)
}

choice! {
    /// The smallest possible choice.
    sale.which, scope = Return { This, That }
}

fn main() {}
