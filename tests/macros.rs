//! Mistakes in a declaration must stop the build, with a message that says what to do.
//!
//! After changing a message on purpose, run this with `TRYBUILD=overwrite` and read the result.

#[test]
fn mistakes_have_clear_messages() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/macros/correct.rs");
    cases.compile_fail("tests/macros/wrong_*.rs");
}
