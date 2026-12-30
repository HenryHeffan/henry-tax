use super::*;
use crate::engine::Fact;
use crate::facts::State;
use crate::facts::retirement_forms::{LocalWithheld, Owner, states};
use crate::ny::tests::{city_couple, city_worker};
use crate::ny::{Agi, Refund, StateWithheld, city};
use crate::scenario::Scenario;
use crate::us;
use crate::us::tests::with_retirement;

const FORM: &str = "retirement_forms/r1";

/// The usual city worker, born on a date, with a payment of $25,000 and no other questions.
fn retired(year: u16, born: (u16, u8, u8), source: RetirementSource) -> Scenario {
    let (y, m, d) = born;
    with_retirement(city_worker(year), "r1", Money::dollars(25_000))
        .set::<BirthDate>(Date::new(y, m, d).unwrap())
        .set::<crate::facts::person::SsnValidForWork>(false)
        .set_on::<Source>(FORM, source)
}

fn dollars<F: Fact<Value = Money>>(scenario: &Scenario) -> Money {
    scenario.eval::<F>().unwrap()
}

fn gap(name: &str) -> String {
    format!("unsupported ny.unhandled.{name} of return/r1")
}

use RetirementSource::{GovernmentPension, IraOrRegularPayments, SomethingElse};

#[test]
fn who_can_leave_it_out() {
    for year in 2023..=2025 {
        let born = |years_ago, month, day| (year - years_ago, month, day);
        let old = retired(year, born(60, 6, 30), IraOrRegularPayments);
        assert_eq!(dollars::<PensionExclusion>(&old), Money::dollars(20_000));
        // 60,000 + 120 + 25,000 - 20,000.
        assert_eq!(dollars::<Agi>(&old), Money::dollars(65_120));
        for turned in [born(60, 7, 1), born(59, 6, 30), born(59, 7, 1)] {
            let scenario = retired(year, turned, IraOrRegularPayments);
            assert_eq!(scenario.blocked::<Refund>(), [gap("unclear_pension")]);
            // New York is the only one that cares.
            assert!(scenario.blocked::<us::Refund>().is_empty());
        }
        let young = retired(year, born(59, 7, 2), IraOrRegularPayments);
        assert_eq!(dollars::<PensionExclusion>(&young), Money::ZERO);
        assert_eq!(dollars::<Agi>(&young), Money::dollars(85_120));
    }
}

#[test]
fn government_pensions_have_no_limit_or_age() {
    let scenario = retired(2025, (1990, 1, 1), GovernmentPension);
    assert_eq!(
        dollars::<GovernmentPensions>(&scenario),
        Money::dollars(25_000)
    );
    assert_eq!(dollars::<PensionExclusion>(&scenario), Money::ZERO);
    assert_eq!(dollars::<Agi>(&scenario), Money::dollars(60_120));
}

// Only part of it could be left out, and nothing on the form says which.
#[test]
fn a_government_pension_moved_to_an_ira() {
    let scenario = retired(2025, (1990, 1, 1), GovernmentPension)
        .set_on::<Ira>(FORM, true)
        .set::<crate::facts::person::HasTaxedIraMoney>(false);
    assert_eq!(dollars::<GovernmentPensions>(&scenario), Money::ZERO);
    assert_eq!(scenario.blocked::<Refund>(), [gap("unclear_pension")]);
}

#[test]
fn other_payments_only_matter_to_someone_old_enough() {
    let old = retired(2025, (1950, 1, 1), SomethingElse);
    assert_eq!(old.blocked::<Refund>(), [gap("unclear_pension")]);
    let turned = retired(2025, (1965, 12, 1), SomethingElse);
    assert_eq!(turned.blocked::<Refund>(), [gap("unclear_pension")]);
    let young = retired(2025, (1990, 1, 1), SomethingElse);
    assert!(young.blocked::<Refund>().is_empty());
}

#[test]
fn the_limit_is_for_each_person() {
    let old = Date::new(1950, 1, 1).unwrap();
    let couple = with_retirement(city_couple(2025), "r1", Money::dollars(30_000));
    let couple = with_retirement(couple, "r2", Money::dollars(15_000))
        .set_on::<BirthDate>("person/p1", old)
        .set_on::<BirthDate>("person/p2", old);
    // Both payments to one person.
    assert_eq!(dollars::<PensionExclusion>(&couple), Money::dollars(20_000));
    let p2 = crate::engine::EntityId::new("p2").unwrap();
    let both = couple.set_on::<Owner>("retirement_forms/r2", p2);
    assert_eq!(dollars::<PensionExclusion>(&both), Money::dollars(35_000));
}

#[test]
fn state_tax_on_a_1099_r() {
    let row = "retirement_forms.states/r1/s1";
    let with = |state| {
        retired(2025, (1990, 1, 1), IraOrRegularPayments)
            .add(row)
            .set_on::<states::State>(row, state)
            .set_on::<states::Withheld>(row, Money::dollars(100))
    };
    // 2,900 is on the W-2.
    assert_eq!(
        dollars::<StateWithheld>(&with(State::NY)),
        Money::dollars(3_000)
    );
    assert_eq!(with(State::NJ).blocked::<Refund>(), [gap("other_state")]);
    let local = with(State::NY).set_on::<LocalWithheld>(FORM, Money::dollars(1));
    assert_eq!(local.blocked::<Refund>(), [gap("withheld_on_1099s")]);
}

// The income limit of $250,000 leaves out what came from an IRA.
#[test]
fn the_school_credit_does_not_count_iras() {
    let pension = with_retirement(city_worker(2025), "r1", Money::dollars(200_000));
    assert_eq!(dollars::<city::SchoolCredit>(&pension), Money::ZERO);
    let ira = pension
        .set_on::<Ira>(FORM, true)
        .set::<crate::facts::person::HasTaxedIraMoney>(false);
    assert_eq!(dollars::<city::SchoolCredit>(&ira), Money::dollars(63));
}
