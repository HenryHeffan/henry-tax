//! The rule graph, its evaluation, money and errors.

mod blocked;
mod decimal;
mod fact;
mod list;
mod money;
mod rule;
#[cfg(test)]
mod samples;
mod value;

pub use henry_tax_macros::{choice, codes, facts, list, rule, unsupported};

pub use blocked::{Blocked, Effect, Eval, Gap};
pub use decimal::{DecimalError, Rounding};
pub use fact::{
    Dependent, EntityId, Fact, FactInfo, FactKey, FactRef, Household, ItemRef, ListKey, Person,
    Return, Scope, ScopeName, Subject,
};
pub use list::{Groups, List};
pub use money::{ExactAmount, Money, Rate, RoundTo};
pub use rule::{
    Basis, Found, In, Input, Read, Rule, Source, Years, all_known, check_reads, check_scope, join,
    unsupported as run_unsupported,
};
pub(crate) use rule::{all_of, read_all};
pub use value::{CodeInfo, FactValue, Kind, Value};
