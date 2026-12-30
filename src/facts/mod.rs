//! World facts and choices about a household, one file per topic.
//!
//! These are what people and their documents tell us. No rule produces one.

mod dividends;
mod filing;
mod interest;
mod ny;
mod w2;

use crate::engine::{Fact, Module};

pub use dividends::*;
pub use filing::*;
pub use interest::*;
pub use ny::*;
pub use w2::*;

pub const MODULE: Module = Module {
    facts: &[
        filing::FACTS,
        person::FACTS,
        w2s::FACTS,
        interest_forms::FACTS,
        dividend_forms::FACTS,
        new_york_person::FACTS,
        new_york::FACTS,
        &[FilingStatus::INFO],
    ],
    lists: &[w2s::LISTS, interest_forms::LISTS, dividend_forms::LISTS],
    ..Module::EMPTY
};
