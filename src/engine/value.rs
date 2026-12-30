//! The kinds of value a fact can have.

use super::date::Date;
use super::fact::EntityId;
use super::money::{Money, Rate};
use super::rule::Years;

/// Any fact's value, once its Rust type no longer matters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Money(Money),
    Rate(Rate),
    Bool(bool),
    Count(u32),
    Date(Date),
    Text(String),
    /// A person or other thing in the household, by its id.
    Id(EntityId),
    /// One of a closed set, such as a filing status or a W-2 box 12 code.
    Code(&'static str),
}

/// What kind of value a fact has, for checking input and choosing a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Money,
    Rate,
    Bool,
    Count,
    Date,
    Text,
    Id,
    Code(&'static [CodeInfo]),
}

impl Kind {
    /// What a box left blank on a paper form means. `None` if blank has no clear meaning.
    pub fn blank(self) -> Option<Value> {
        match self {
            Self::Money => Money::BLANK.map(Value::Money),
            Self::Bool => bool::BLANK.map(Value::Bool),
            _ => None,
        }
    }
}

/// One member of a closed set, and the years it can be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CodeInfo {
    pub text: &'static str,
    pub years: Years,
}

/// A Rust type that a fact can have.
#[diagnostic::on_unimplemented(
    message = "a fact can't have the type `{Self}`",
    note = "use Money, Rate, bool, u32, Date, String, EntityId, or a type made by `codes!` or `choice!`"
)]
pub trait FactValue: Sized {
    const KIND: Kind;

    /// What a box left blank on a paper form means. `None` if blank has no clear meaning.
    const BLANK: Option<Self> = None;

    fn into_value(self) -> Value;

    /// `None` if the value is of another kind.
    fn from_value(value: Value) -> Option<Self>;
}

macro_rules! simple_values {
    ($($kind:ident: $type:ty = $blank:expr;)+) => {$(
        impl FactValue for $type {
            const KIND: Kind = Kind::$kind;
            const BLANK: Option<Self> = $blank;

            fn into_value(self) -> Value {
                Value::$kind(self)
            }

            fn from_value(value: Value) -> Option<Self> {
                match value {
                    Value::$kind(value) => Some(value),
                    _ => None,
                }
            }
        }
    )+};
}

simple_values! {
    Money: Money = Some(Money::ZERO);
    Rate: Rate = None;
    Bool: bool = Some(false);
    Count: u32 = None;
    Date: Date = None;
    Text: String = None;
    Id: EntityId = None;
}
