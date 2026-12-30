//! Problems that the linter should accept, each with a reason. One that no longer matches
//! anything is itself a problem.

use super::{Check, Exception};

pub const EXCEPTIONS: &[Exception] = &[
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.dividend_forms.payer",
        reason: "Copied from the form, for the forms and screens of A6 and A7",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.mortgages.lender",
        reason: "Helps people tell their entries apart, and may go on a form",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.deductions.paid_to",
        reason: "Helps people tell their entries apart, and may go on a form",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.retirement_forms.payer",
        reason: "Copied from the form, for the forms and screens of A6 and A7",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.interest_forms.payer",
        reason: "Copied from the form, for the forms and screens of A6 and A7",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.w2s.employer_ein",
        reason: "Copied from the form, for the forms and screens of A6 and A7",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.w2s.localities.name",
        reason: "Copied from the form, for the forms and screens of A6 and A7",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.w2s.localities.wages",
        reason: "Copied from the form, for the forms and screens of A6 and A7",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.w2s.other.label",
        reason: "Copied from the form, for the forms and screens of A6 and A7",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.w2s.retirement_plan",
        reason: "Copied from the form, for the forms and screens of A6 and A7",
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
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.w2s.states.wages",
        reason: "Copied from the form, for the forms and screens of A6 and A7",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "facts.w2s.third_party_sick_pay",
        reason: "Copied from the form, for the forms and screens of A6 and A7",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "ny.amount_owed",
        reason: "A final result. The form maps of A6 will show it",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "ny.refund",
        reason: "A final result. The form maps of A6 will show it",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "us.amount_owed",
        reason: "A final result. The form maps of A6 will show it",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "us.refund",
        reason: "A final result. The form maps of A6 will show it",
    },
];
