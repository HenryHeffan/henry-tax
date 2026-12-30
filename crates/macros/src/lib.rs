//! The macros used to declare rules, choices and unsupported cases.
//!
//! They only work inside the `henry-tax` crate, because what they write refers to
//! `crate::engine`.

mod codes;
mod facts;
mod json;
mod params;
mod parse;
mod rule;

use proc_macro::TokenStream;

/// Declares a rule: a function that works out one fact.
///
/// ```ignore
/// #[rule(fact = us::TaxableIncome, scope = Return, years = 2018.., cite = "...")]
/// fn taxable_income(agi: In<us::Agi>, deductions: In<us::TotalDeductions>) -> Eval<Money> {
/// ```
///
/// This makes a `Rule` constant with the function's name in capitals, here `TAXABLE_INCOME`.
#[proc_macro_attribute]
pub fn rule(about: TokenStream, function: TokenStream) -> TokenStream {
    finish(rule::rule(about.into(), function.into()))
}

/// Declares law that we don't handle, and the fact that detects it.
///
/// ```ignore
/// unsupported! {
///     fact = us::ForeignTaxCredit,
///     years = 2024..,
///     applies_if = facts::PaidForeignTax,
///     otherwise = Money::ZERO,
///     effect = MayOverpay,
///     reason = "We can't work out the foreign tax credit yet.",
/// }
/// ```
///
/// This makes a `Rule` constant with the fact's name in capitals, here `FOREIGN_TAX_CREDIT`.
#[proc_macro]
pub fn unsupported(input: TokenStream) -> TokenStream {
    finish(rule::unsupported(input.into()))
}

/// Declares facts that share a namespace and a scope.
///
/// ```ignore
/// facts! {
///     us, scope = Return {
///         /// Adjusted gross income.
///         agi: Money,
///     }
/// }
/// ```
///
/// A fact that people tell us needs a question too, as in `#[ask("When were you born?")]`, unless
/// it has a box to copy it from. A long one is easier to read as a short question and a hint:
/// `#[ask("When were you born?", "Use the date on your birth certificate.")]`.
///
/// This makes the type `Agi`, for the fact `us.agi`. Use it inside the module for the namespace.
/// A longer name such as `us.person` puts the types in a module of their own, here `person`.
/// A module can hold one `facts!`, so each scope other than the main one needs a longer name.
#[proc_macro]
pub fn facts(input: TokenStream) -> TokenStream {
    finish(facts::facts(input.into()))
}

/// Declares a kind of document that repeats, with its boxes and the rows inside it.
///
/// ```ignore
/// list! {
///     /// One Form W-2, copied as printed.
///     facts.w2s, belongs_to = owner {
///         /// Whose W-2 it is.
///         owner: EntityId,
///         /// Wages, tips and other compensation.
///         #[paper("1")]
///         wages: Money,
///         /// One amount with a code.
///         #[paper("12")]
///         coded: {
///             /// The code, which gives the amount its meaning.
///             code: W2Code,
///             /// The amount beside the code.
///             amount: Money,
///         },
///     }
/// }
/// ```
///
/// This makes the list `W2s`, and a module `w2s` with a type for each fact, such as `w2s::Wages`
/// and `w2s::coded::Amount`. `Complete` says whether the user has listed them all.
#[proc_macro]
pub fn list(input: TokenStream) -> TokenStream {
    finish(facts::list(input.into()))
}

/// Declares yearly numbers, which are read from `<from>/<year>.json` when the project builds.
///
/// ```ignore
/// params! {
///     us, from = "params/us", years = 2023..=2025 {
///         /// The basic standard deduction.
///         standard_deduction: Money by FilingStatus,
///         /// A limit that started in 2025.
///         car_loan_limit: Money in 2025..,
///     }
/// }
/// ```
///
/// A rule reads one with `Param<StandardDeduction>`. A number that is missing, has no source or
/// would be floating point stops the build.
#[proc_macro]
pub fn params(input: TokenStream) -> TokenStream {
    finish(params::params(input.into()))
}

/// Declares a closed set of codes printed on a document, and the years each can appear.
///
/// ```ignore
/// codes! {
///     /// The codes in box 12 of Form W-2.
///     W2Code { D, E, II: 2024.., TA: 2026.. }
/// }
/// ```
#[proc_macro]
pub fn codes(input: TokenStream) -> TokenStream {
    finish(codes::codes(input.into()))
}

/// Says what becomes of each code in a set: the rule that reads it, or why it has no effect.
///
/// ```ignore
/// outcomes! {
///     facts::W2Code {
///         D => ELECTIVE_DEFERRALS,
///         DD => "The cost of health coverage is only for information.",
///     }
/// }
/// ```
///
/// This makes the constant `W2_CODE_OUTCOMES`. Leaving out a code stops the build.
#[proc_macro]
pub fn outcomes(input: TokenStream) -> TokenStream {
    finish(codes::outcomes(input.into()))
}

/// Declares a choice the user makes, which the optimizer can compare.
///
/// ```ignore
/// choice! {
///     /// How the return is filed.
///     facts.filing_status, scope = Return { Single, MarriedJoint, MarriedSeparate }
/// }
/// ```
///
/// This makes one type, `FilingStatus`, which is both the fact and its value. In saved returns
/// the options are written like `married_joint`.
#[proc_macro]
pub fn choice(input: TokenStream) -> TokenStream {
    finish(codes::choice(input.into()))
}

fn finish(result: syn::Result<proc_macro2::TokenStream>) -> TokenStream {
    result
        .unwrap_or_else(|error| error.to_compile_error())
        .into()
}
