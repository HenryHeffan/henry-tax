//! Problems that the linter should accept, each with a reason. One that no longer matches
//! anything is itself a problem.

use super::{Check, Exception};

pub const EXCEPTIONS: &[Exception] = &[
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.mortgages.lender",
        reason: "Helps people tell their entries apart, and may go on a form",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.student_loans.lender",
        reason: "Helps people tell their entries apart",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.deductions.paid_to",
        reason: "Helps people tell their entries apart, and may go on a form",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.w2s.localities.name",
        reason: "Helps people check their entries. Form IT-2 takes a set name for each place",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.w2s.social_security_tips",
        reason: "Copied from the form, for the forms and screens of A6 and A7",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.w2s.social_security_wages",
        reason: "Copied from the form, for the forms and screens of A6 and A7",
    },
];
