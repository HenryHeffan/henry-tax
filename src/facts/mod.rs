//! World facts and choices about a household, one file per topic.
//!
//! These are what people and their documents tell us. No rule produces one.

mod benefits;
mod brokers;
mod business;
mod care;
mod children;
mod details;
mod dividends;
mod education;
mod filing;
mod interest;
mod itemized;
mod loans;
mod ma;
mod ny;
mod other_state_tax;
mod retirement;
mod unemployment;
mod w2;

use crate::engine::{Fact, Module};

pub use benefits::*;
pub use brokers::*;
pub use business::*;
pub use care::*;
pub use children::*;
pub use details::*;
pub use dividends::*;
pub use education::*;
pub use filing::*;
pub use interest::*;
pub use itemized::*;
pub use loans::*;
pub use ma::*;
pub use ny::*;
pub use other_state_tax::*;
pub use retirement::*;
pub use unemployment::*;
pub use w2::*;

pub const MODULE: Module = Module {
    facts: &[
        filing::FACTS,
        person::FACTS,
        dependents::FACTS,
        dependent::FACTS,
        w2s::FACTS,
        interest_forms::FACTS,
        dividend_forms::FACTS,
        broker_forms::FACTS,
        businesses::FACTS,
        retirement_forms::FACTS,
        benefit_forms::FACTS,
        unemployment_forms::FACTS,
        student_loans::FACTS,
        car_loans::FACTS,
        care_providers::FACTS,
        students::FACTS,
        mortgages::FACTS,
        deductions::FACTS,
        new_york_person::FACTS,
        new_york::FACTS,
        other_states::FACTS,
        massachusetts_person::FACTS,
        massachusetts::FACTS,
        identity::FACTS,
        contact::FACTS,
        designee::FACTS,
        refund::FACTS,
        &[
            FederalDeduction::INFO,
            FilingStatus::INFO,
            AccountKind::INFO,
            Relationship::INFO,
        ],
    ],
    lists: &[
        w2s::LISTS,
        interest_forms::LISTS,
        dividend_forms::LISTS,
        broker_forms::LISTS,
        businesses::LISTS,
        retirement_forms::LISTS,
        benefit_forms::LISTS,
        unemployment_forms::LISTS,
        student_loans::LISTS,
        car_loans::LISTS,
        care_providers::LISTS,
        other_states::LISTS,
        students::LISTS,
        mortgages::LISTS,
        deductions::LISTS,
        DEPENDENTS,
    ],
    ..Module::EMPTY
};
