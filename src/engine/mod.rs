//! The rule graph, its evaluation, money and errors.

mod answers;
mod blocked;
mod date;
mod decimal;
mod evaluation;
mod fact;
mod list;
mod money;
mod param;
mod rule;
mod ruleset;
#[cfg(test)]
pub(crate) mod samples;
mod value;

pub use henry_tax_macros::{choice, codes, facts, list, outcomes, params, rule, unsupported};

pub use answers::{AnswerProblem, Answers, TaxReturn};
pub use blocked::{Blocked, Effect, Eval, Gap};
pub use date::{Date, NotADate};
pub use decimal::{DecimalError, Rounding};
pub use evaluation::{By, Evaluation, Step};
pub use fact::{
    Dependent, EntityId, Fact, FactInfo, FactKey, FactRef, Household, ItemRef, ListKey, Person,
    Return, Scope, ScopeName, Subject,
};
pub use list::{Groups, List};
pub use money::{ExactAmount, Money, Rate, RoundTo};
pub use param::{Brackets, Param, ParamInfo, Parameter, Schedule};
pub use rule::{
    Basis, Found, In, Input, Read, Rule, Source, Years, all_known, any_known, check_reads,
    check_scope, join, unsupported as run_unsupported,
};
pub(crate) use rule::{all_of, read_all};
pub use ruleset::{CodeOutcomes, ListInfo, Module, Outcome, Ruleset, RulesetProblem};
pub use value::{CodeInfo, FactValue, Kind, Value};
