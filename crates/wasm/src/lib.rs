//! WebAssembly bindings for the public library, used by the npm package and the app.
//!
//! Everything goes in and out as JSON text. Its types are generated for TypeScript by
//! `cargo xtask engine`.

use henry_tax::api;
use wasm_bindgen::prelude::wasm_bindgen;

/// The years that can be prepared.
#[wasm_bindgen]
pub fn years() -> Vec<u16> {
    api::years()
}

/// Every question, box, code and result for a year.
#[wasm_bindgen]
pub fn describe(year: u16) -> Result<String, String> {
    api::describe(year)
}

/// Works out a saved return.
#[wasm_bindgen]
pub fn evaluate(saved: &str) -> Result<String, String> {
    api::evaluate(saved)
}

/// What each option of an open choice leads to, over all of the named returns together.
#[wasm_bindgen]
#[allow(
    clippy::needless_pass_by_value,
    reason = "bindings can't borrow a list of text"
)]
pub fn compare(saved: &str, returns: Vec<String>) -> Result<String, String> {
    api::compare(saved, &returns)
}

/// Every official form for a saved return, and what stops each from being final.
#[cfg(feature = "pdf")]
#[wasm_bindgen]
pub fn forms(saved: &str) -> Result<String, String> {
    api::forms(saved)
}

/// Every form that one agency gets, as one PDF to print. `names` are the forms, and `blanks` is each
/// one's official PDF, one after another, with their `sizes` in bytes.
#[cfg(feature = "pdf")]
#[wasm_bindgen]
pub fn bind(
    saved: &str,
    agency: &str,
    of: &str,
    draft: bool,
    names: Vec<String>,
    sizes: &[u32],
    mut blanks: &[u8],
) -> Result<Vec<u8>, String> {
    let mut each = Vec::new();
    for (name, size) in names.into_iter().zip(sizes) {
        let size = usize::try_from(*size).map_err(|error| error.to_string())?;
        let (blank, rest) = blanks.split_at_checked(size).ok_or("a form is cut off")?;
        each.push((name, blank));
        blanks = rest;
    }
    api::package(saved, agency, of, draft, &each)
}

/// How one result was worked out.
#[wasm_bindgen]
pub fn explain(saved: &str, fact: &str, of: &str) -> Result<String, String> {
    api::explain(saved, fact, of)
}
