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

/// Every official form for a saved return, and what stops each from being final.
#[cfg(feature = "pdf")]
#[wasm_bindgen]
pub fn forms(saved: &str) -> Result<String, String> {
    api::forms(saved)
}

/// One official form, filled in. `blank` is the agency's own PDF.
#[cfg(feature = "pdf")]
#[wasm_bindgen]
pub fn pdf(
    saved: &str,
    form: &str,
    of: &str,
    draft: bool,
    blank: &[u8],
) -> Result<Vec<u8>, String> {
    api::pdf(saved, form, of, draft, blank)
}

/// How one result was worked out.
#[wasm_bindgen]
pub fn explain(saved: &str, fact: &str, of: &str) -> Result<String, String> {
    api::explain(saved, fact, of)
}
