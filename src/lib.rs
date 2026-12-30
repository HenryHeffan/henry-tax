//! Prepares US federal and state income tax returns.
//!
//! Each module below is a namespace. Which ones it may use is listed in
//! `xtask/src/boundaries.rs` and checked by `cargo xtask check`.

pub mod api;
#[cfg(feature = "cases")]
pub mod cases;
#[allow(
    dead_code,
    unused_imports,
    unused_macros,
    reason = "no rules use the engine until milestone 1"
)]
mod engine;
mod facts;
#[cfg(any(feature = "pdf", feature = "lint"))]
mod forms;
mod ga;
#[cfg(feature = "lint")]
pub mod lint;
mod ma;
mod ny;
mod optimizer;
#[allow(dead_code, reason = "the public interface arrives with F11")]
mod rulebook;
#[allow(
    dead_code,
    unused_imports,
    reason = "the public interface arrives with F11"
)]
mod save;
#[cfg(test)]
mod scenario;
mod us;
