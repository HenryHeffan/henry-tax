//! What Schedule HC says about health insurance.

use super::person;
use crate::engine::{Eval, In, Person, Rule, rule};
use crate::facts::HealthInsurance as Insurance;
use crate::facts::massachusetts_person::{self, HealthInsurance};

#[rule(
    fact = person::InsuredAllYear,
    scope = Person,
    years = 2023..,
    cite = "Schedule HC Instructions, line 3",
)]
fn insured_all_year(kind: In<HealthInsurance>) -> Eval<bool> {
    Ok(kind.get()? != Insurance::NotAllYear)
}

#[rule(
    fact = person::HasPrivateInsurance,
    scope = Person,
    years = 2023..,
    cite = "Schedule HC Instructions, line 4a",
)]
pub fn has_private_insurance(kind: In<HealthInsurance>) -> Eval<bool> {
    Ok(matches!(
        kind.get()?,
        Insurance::Private | Insurance::TwoPrivate
    ))
}

// For another program, the form only wants its name.
#[rule(
    fact = person::Insurer,
    scope = Person,
    years = 2023..,
    cite = "Schedule HC Instructions, lines 4a, 4e and 4f",
)]
pub fn insurer(
    kind: In<HealthInsurance>,
    answer: In<massachusetts_person::Insurer>,
) -> Eval<String> {
    if matches!(
        kind.get()?,
        Insurance::Private | Insurance::TwoPrivate | Insurance::OtherProgram
    ) {
        answer.get()
    } else {
        Ok(String::new())
    }
}

#[rule(
    fact = person::InsurerId,
    scope = Person,
    years = 2023..=2023,
    cite = "Schedule HC (2023), lines 4f and 4g",
)]
fn insurer_id(
    kind: In<HealthInsurance>,
    answer: In<massachusetts_person::InsurerId>,
) -> Eval<String> {
    if matches!(kind.get()?, Insurance::Private | Insurance::TwoPrivate) {
        answer.get()
    } else {
        Ok(String::new())
    }
}

#[rule(
    fact = person::SubscriberNumber,
    scope = Person,
    years = 2023..,
    cite = "Schedule HC Instructions, lines 4a and 4f",
)]
fn subscriber_number(
    kind: In<HealthInsurance>,
    answer: In<massachusetts_person::SubscriberNumber>,
) -> Eval<String> {
    if matches!(kind.get()?, Insurance::Private | Insurance::TwoPrivate) {
        answer.get()
    } else {
        Ok(String::new())
    }
}

#[rule(
    fact = person::SecondInsurer,
    scope = Person,
    years = 2023..,
    cite = "Schedule HC Instructions, lines 4a and 4f",
)]
fn second_insurer(
    kind: In<HealthInsurance>,
    answer: In<massachusetts_person::SecondInsurer>,
) -> Eval<String> {
    if kind.get()? == Insurance::TwoPrivate {
        answer.get()
    } else {
        Ok(String::new())
    }
}

#[rule(
    fact = person::SecondInsurerId,
    scope = Person,
    years = 2023..=2023,
    cite = "Schedule HC (2023), lines 4f and 4g",
)]
fn second_insurer_id(
    kind: In<HealthInsurance>,
    answer: In<massachusetts_person::SecondInsurerId>,
) -> Eval<String> {
    if kind.get()? == Insurance::TwoPrivate {
        answer.get()
    } else {
        Ok(String::new())
    }
}

#[rule(
    fact = person::SecondSubscriberNumber,
    scope = Person,
    years = 2023..,
    cite = "Schedule HC Instructions, lines 4a and 4f",
)]
fn second_subscriber_number(
    kind: In<HealthInsurance>,
    answer: In<massachusetts_person::SecondSubscriberNumber>,
) -> Eval<String> {
    if kind.get()? == Insurance::TwoPrivate {
        answer.get()
    } else {
        Ok(String::new())
    }
}

pub const RULES: &[Rule] = &[
    INSURED_ALL_YEAR,
    HAS_PRIVATE_INSURANCE,
    INSURER,
    INSURER_ID,
    SUBSCRIBER_NUMBER,
    SECOND_INSURER,
    SECOND_INSURER_ID,
    SECOND_SUBSCRIBER_NUMBER,
];
