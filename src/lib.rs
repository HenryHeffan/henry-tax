//! Prepares US federal and state income tax returns.
//!
//! Each module below is a namespace. Which ones it may use is listed in
//! `xtask/src/boundaries.rs` and checked by `cargo xtask check`.

#[allow(
    dead_code,
    unused_imports,
    unused_macros,
    reason = "nothing uses the core types until F4"
)]
mod engine;
mod facts;
mod forms;
mod ga;
#[cfg(feature = "lint")]
pub mod lint;
mod ma;
mod ny;
mod optimizer;
mod rulebook;
mod us;
