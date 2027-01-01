//! Tests of the New York rules together. Every person and form here is invented.

use super::*;
use crate::engine::{EntityId, Fact};
use crate::facts::other_states as elsewhere;
use crate::facts::person::HomeState;
use crate::facts::w2s::{localities, other, states};
use crate::facts::{
    self, Box14Kind, CityResidence, FilingStatus, HadOtherStateTax, State, TaxPlace,
    dividend_forms, interest_forms, new_york, new_york_person, unemployment_forms,
};
use crate::scenario::Scenario;
use crate::us;
use crate::us::tests::{
    filer, married, with_deduction, with_dividends, with_interest, with_unemployment, with_w2,
    worker,
};

const YEARS: std::ops::RangeInclusive<u16> = 2023..=2025;

/// Adds the answers that only New York needs.
fn new_yorker(scenario: Scenario, city: bool) -> Scenario {
    scenario
        .set::<new_york::HasOtherChanges>(false)
        .set::<new_york::HasOtherCredits>(false)
        .set::<new_york::OwesUseTax>(false)
        .set::<HomeState>(facts::HomeState::NY)
        .set::<new_york_person::CityResidence>(if city {
            CityResidence::AllYear
        } else {
            CityResidence::No
        })
        .set::<new_york_person::HasCityLivingQuarters>(false)
        .set::<new_york_person::HadYonkersTies>(false)
}

fn with_state(scenario: Scenario, row: &str, state: State, withheld: Money) -> Scenario {
    let about = &format!("w2s.states/w1/{row}");
    scenario
        .add(about)
        .set_on::<states::State>(about, state)
        .set_on::<states::Withheld>(about, withheld)
}

fn with_place(scenario: Scenario, row: &str, place: TaxPlace, withheld: Money) -> Scenario {
    let about = &format!("w2s.localities/w1/{row}");
    scenario
        .add(about)
        .set_on::<localities::Place>(about, place)
        .set_on::<localities::Withheld>(about, withheld)
}

/// A city resident with wages of $60,000 and interest of $120, with $2,900 withheld for the state
/// and $2,000 for the city.
pub fn city_worker(year: u16) -> Scenario {
    let scenario = new_yorker(worker(year), true);
    let scenario = with_state(scenario, "s1", State::NY, Money::dollars(2_900));
    with_place(scenario, "l1", TaxPlace::NewYorkCity, Money::dollars(2_000))
}

fn dollars<F: Fact<Value = Money>>(scenario: &Scenario) -> Money {
    scenario.eval::<F>().unwrap()
}

/// An amount for the other state `s2`.
fn dollars_there<F: Fact<Value = Money>>(scenario: &Scenario) -> Money {
    scenario.eval_on::<F>("other_states/s2").unwrap()
}

fn gap(name: &str) -> String {
    format!("unsupported ny.{name} of return/r1")
}

#[test]
fn a_whole_return() {
    for year in YEARS {
        let worker = city_worker(year);
        // 60,120 - 8,000 = 52,120. Both printed tables have a row from 52,100 to 52,150.
        assert_eq!(dollars::<TaxableIncome>(&worker), Money::dollars(52_120));
        assert_eq!(dollars::<IncomeTax>(&worker), Money::dollars(2_702));
        assert_eq!(dollars::<city::IncomeTax>(&worker), Money::dollars(1_895));
        assert_eq!(dollars::<HouseholdCredit>(&worker), Money::ZERO);
        assert_eq!(dollars::<TotalTax>(&worker), Money::dollars(4_597));
        // 21 + 0.228% of 40,120, which is 91.47, makes 112.47.
        assert_eq!(dollars::<city::SchoolCredit>(&worker), Money::dollars(63));
        assert_eq!(
            dollars::<city::SchoolCreditRateReduction>(&worker),
            Money::dollars(112)
        );
        assert_eq!(dollars::<TotalPayments>(&worker), Money::dollars(5_075));
        assert_eq!(dollars::<Refund>(&worker), Money::dollars(478));
        assert_eq!(dollars::<AmountOwed>(&worker), Money::ZERO);
    }
}

#[test]
fn outside_the_city() {
    let scenario = new_yorker(worker(2025), false);
    let scenario = with_state(scenario, "s1", State::NY, Money::dollars(2_700));
    // Tax that was withheld by mistake still comes back.
    let scenario = with_place(scenario, "l1", TaxPlace::NewYorkCity, Money::dollars(1));
    let scenario = with_place(scenario, "l2", TaxPlace::SomewhereElse, Money::dollars(50));
    assert_eq!(dollars::<city::IncomeTax>(&scenario), Money::ZERO);
    assert_eq!(dollars::<city::HouseholdCredit>(&scenario), Money::ZERO);
    assert_eq!(dollars::<city::SchoolCredit>(&scenario), Money::ZERO);
    assert_eq!(
        dollars::<city::SchoolCreditRateReduction>(&scenario),
        Money::ZERO
    );
    assert_eq!(dollars::<TotalTax>(&scenario), Money::dollars(2_702));
    assert_eq!(dollars::<TotalPayments>(&scenario), Money::dollars(2_701));
    assert_eq!(dollars::<AmountOwed>(&scenario), Money::dollars(1));
    assert_eq!(dollars::<Refund>(&scenario), Money::ZERO);
}

#[test]
fn us_bonds_are_not_taxed() {
    let scenario = with_interest(filer(2025), "i1", Money::ZERO, Money::cents(50_050));
    let scenario = with_w2(scenario, "w1", Money::dollars(50_000), Money::ZERO);
    let scenario = new_yorker(scenario, true);
    assert_eq!(dollars::<us::Agi>(&scenario), Money::dollars(50_501));
    assert_eq!(dollars::<UsBondInterest>(&scenario), Money::dollars(501));
    assert_eq!(dollars::<Agi>(&scenario), Money::dollars(50_000));
    let changed = scenario.set::<OtherChanges>(Money::dollars(-10));
    assert_eq!(dollars::<Agi>(&changed), Money::dollars(49_990));
}

#[test]
fn deductions_never_make_income_negative() {
    for (agi, taxable) in [(-5, 0), (7_999, 0), (8_000, 0), (8_001, 1)] {
        let scenario = city_worker(2025).set::<Agi>(Money::dollars(agi));
        assert_eq!(dollars::<TaxableIncome>(&scenario), Money::dollars(taxable));
    }
}

#[test]
fn household_credits() {
    for year in YEARS {
        // Tables 1 and 4: "over" one amount "but not over" the next.
        for (agi, state, city) in [
            (-100, 75, 15),
            (0, 75, 15),
            (5_000, 75, 15),
            (5_001, 60, 15),
            (6_000, 60, 15),
            (6_001, 50, 15),
            (7_000, 50, 15),
            (7_001, 45, 15),
            (10_000, 45, 15),
            (10_001, 45, 10),
            (12_500, 45, 10),
            (12_501, 45, 0),
            (20_000, 45, 0),
            (20_001, 40, 0),
            (25_000, 40, 0),
            (25_001, 20, 0),
            (28_000, 20, 0),
            (28_001, 0, 0),
        ] {
            let scenario = city_worker(year)
                .set::<us::Agi>(Money::dollars(agi))
                .set::<new_york::HasBuildAmericaInterest>(false);
            assert_eq!(
                dollars::<HouseholdCredit>(&scenario),
                Money::dollars(state),
                "{agi}"
            );
            assert_eq!(
                dollars::<city::HouseholdCredit>(&scenario),
                Money::dollars(city),
                "{agi}"
            );
        }
    }
    // Neither can go below zero.
    let scenario = city_worker(2025)
        .set::<IncomeTax>(Money::dollars(100))
        .set::<HouseholdCredit>(Money::dollars(75))
        .set::<city::IncomeTax>(Money::dollars(10))
        .set::<city::HouseholdCredit>(Money::dollars(15))
        .set::<UseTax>(Money::dollars(3));
    assert_eq!(dollars::<TaxAfterCredits>(&scenario), Money::dollars(25));
    assert_eq!(dollars::<city::TaxAfterCredits>(&scenario), Money::ZERO);
    assert_eq!(dollars::<TotalTax>(&scenario), Money::dollars(28));
    let scenario = scenario.set::<HouseholdCredit>(Money::dollars(101));
    assert_eq!(dollars::<TaxAfterCredits>(&scenario), Money::ZERO);
}

#[test]
fn school_tax_credits() {
    let taxable = |amount| city_worker(2025).set::<TaxableIncome>(Money::dollars(amount));
    // 0.171% up to 12,000, then 21 plus 0.228% of the rest.
    for (amount, credit) in [
        (0, 0),
        (292, 0),
        (293, 1),
        (12_000, 21),
        (12_001, 21),
        (13_000, 23),
    ] {
        let found = dollars::<city::SchoolCreditRateReduction>(&taxable(amount));
        assert_eq!(found, Money::dollars(credit), "{amount}");
    }
    let income = |amount| {
        city_worker(2025)
            .set::<us::Agi>(Money::dollars(amount))
            .set::<TaxableIncome>(Money::dollars(12_000))
    };
    for (amount, fixed, rate) in [
        (249_999, 63, 21),
        (250_000, 63, 21),
        (250_001, 0, 21),
        (499_999, 0, 21),
        (500_000, 0, 21),
        (500_001, 0, 0),
    ] {
        let scenario = income(amount);
        assert_eq!(
            dollars::<city::SchoolCredit>(&scenario),
            Money::dollars(fixed)
        );
        assert_eq!(
            dollars::<city::SchoolCreditRateReduction>(&scenario),
            Money::dollars(rate)
        );
    }
}

#[test]
fn withheld_tax_is_the_sum_of_the_whole_dollars_on_the_attached_forms() {
    for year in YEARS {
        for (cents, each) in [(49, 0), (50, 1), (51, 1)] {
            let cents = Money::cents(cents);
            let scenario = with_state(city_worker(year), "s2", State::NY, cents);
            let scenario = with_state(scenario, "s3", State::NY, cents);
            let scenario = with_place(scenario, "l2", TaxPlace::NewYorkCity, cents);
            let scenario = with_place(scenario, "l3", TaxPlace::NewYorkCity, cents);
            let withheld = dollars::<StateWithheld>(&scenario);
            assert_eq!(withheld, Money::dollars(2_900 + 2 * each), "{year}");
            let withheld = dollars::<city::Withheld>(&scenario);
            assert_eq!(withheld, Money::dollars(2_000 + 2 * each), "{year}");
        }
        // Forms 1099-G aren't copied onto another form, so their cents are added first.
        let mut scenario = city_worker(year);
        for id in ["u1", "u2"] {
            let about = &format!("unemployment_forms/{id}");
            scenario = with_unemployment(scenario, id, Money::dollars(1))
                .set_on::<unemployment_forms::StateWithheld>(about, Money::cents(25));
        }
        let withheld = dollars::<StateWithheld>(&scenario);
        assert_eq!(withheld, Money::dollars(2_901), "{year}");
    }
}

/// Checks that a change to an ordinary return stops the New York refund, for one reason only, and
/// leaves the federal one alone.
fn stops(change: impl Fn(Scenario) -> Scenario, name: &str) {
    for year in YEARS {
        let changed = change(city_worker(year));
        assert_eq!(changed.blocked::<Refund>(), [gap(name)], "{year}");
        assert!(changed.blocked::<us::Refund>().is_empty());
    }
}

#[test]
fn answers_that_stop_the_return() {
    stops(
        |s| s.set::<new_york::HasOtherChanges>(true),
        "other_changes",
    );
    stops(
        |s| s.set::<new_york::HasOtherCredits>(true),
        "refundable_credits",
    );
    stops(|s| s.set::<new_york::OwesUseTax>(true), "use_tax");
    stops(
        |s| s.set::<new_york_person::CityResidence>(CityResidence::PartOfYear),
        "unhandled.part_year_city_resident",
    );
    stops(
        |s| s.set::<new_york_person::HadYonkersTies>(true),
        "unhandled.yonkers",
    );
}

#[test]
fn a_city_home_can_make_someone_a_resident() {
    for year in YEARS {
        let outside = new_yorker(worker(year), false);
        assert!(outside.blocked::<Refund>().is_empty());
        let home = outside.set::<new_york_person::HasCityLivingQuarters>(true);
        assert_eq!(
            home.blocked::<Refund>(),
            ["facts.new_york_person.days_in_city of person/p1"]
        );
        let days = |days| {
            home.clone()
                .set::<new_york_person::DaysInCity>(days)
                .blocked::<Refund>()
        };
        assert!(days(183).is_empty());
        let resident = [gap("unhandled.possible_city_resident")];
        assert_eq!(days(184), resident);
        assert_eq!(days(185), resident);
    }
    // It counts whichever of a couple has the home, so both are asked.
    let about = "person/p2";
    let couple = city_couple(2025)
        .set::<new_york_person::CityResidence>(CityResidence::No)
        .set::<new_york_person::HasCityLivingQuarters>(true)
        .set::<new_york_person::DaysInCity>(100)
        .set_on::<new_york_person::CityResidence>(about, CityResidence::No)
        .set_on::<new_york_person::HasCityLivingQuarters>(about, false);
    assert_eq!(
        couple.blocked::<Refund>(),
        ["facts.new_york_person.days_in_city of person/p2"]
    );
    let days = |days| {
        couple
            .clone()
            .set_on::<new_york_person::DaysInCity>(about, days)
    };
    assert_eq!(days(90).eval::<DaysInCity>(), Ok(100));
    assert!(days(183).blocked::<Refund>().is_empty());
    assert_eq!(
        days(184).blocked::<Refund>(),
        [gap("unhandled.possible_city_resident")]
    );
    // A resident all year is taxed whether or not they count days.
    let resident = city_worker(2025)
        .set::<new_york_person::HasCityLivingQuarters>(true)
        .set::<new_york_person::DaysInCity>(300);
    assert!(resident.blocked::<Refund>().is_empty());
    // They leave this out of the form.
    assert_eq!(resident.eval::<HasCityLivingQuarters>(), Ok(false));
}

#[test]
fn only_new_yorkers_get_this_return() {
    for state in [
        facts::HomeState::NJ,
        facts::HomeState::MoreThanOne,
        facts::HomeState::NoState,
    ] {
        stops(
            |s| s.set::<HomeState>(state),
            "unhandled.not_resident_all_year",
        );
    }
    let spouse = city_couple(2025).set_on::<HomeState>("person/p2", facts::HomeState::NJ);
    assert_eq!(
        spouse.blocked::<Refund>(),
        [gap("unhandled.not_resident_all_year")]
    );
}

/// Adds pay that New Jersey taxed, which is part of the wages on the same W-2.
fn taxed_in_new_jersey(scenario: Scenario, pay: i64, tax: i64) -> Scenario {
    taxed_in(scenario, "s2", State::NJ, pay, tax)
}

/// The same for any state. The row on the W-2 and the entry for the state have the same name.
fn taxed_in(scenario: Scenario, row: &str, state: State, pay: i64, tax: i64) -> Scenario {
    let entry = format!("other_states/{row}");
    with_state(scenario, row, state, Money::dollars(900))
        .set_on::<states::Wages>(&format!("w2s.states/w1/{row}"), Money::dollars(pay))
        .set::<HadOtherStateTax>(true)
        .set::<elsewhere::Complete>(true)
        .add(&entry)
        .set_on::<elsewhere::Owner>(&entry, EntityId::new("p1").unwrap())
        .set_on::<elsewhere::State>(&entry, state)
        .set_on::<elsewhere::IsUnusual>(&entry, false)
        .set_on::<elsewhere::Pay>(&entry, Money::dollars(pay))
        .set_on::<elsewhere::Tax>(&entry, Money::dollars(tax))
        .set_on::<elsewhere::AlreadyPaid>(&entry, Money::dollars(900))
}

#[test]
fn tax_charged_by_another_state_is_a_credit() {
    for year in YEARS {
        // 30,000 / 60,120 = 0.4990, and 2,702 x 0.4990 = 1,348.30.
        for (tax, credit) in [
            (0, 0),
            (700, 700),
            (1_347, 1_347),
            (1_348, 1_348),
            (1_349, 1_348),
        ] {
            let worker = taxed_in_new_jersey(city_worker(year), 30_000, tax);
            assert_eq!(
                dollars_there::<other_state::Limit>(&worker),
                Money::dollars(1_348)
            );
            assert_eq!(dollars::<ResidentCredit>(&worker), Money::dollars(credit));
            assert_eq!(dollars::<TotalCredits>(&worker), Money::dollars(credit));
            assert_eq!(
                dollars::<TaxAfterCredits>(&worker),
                Money::dollars(2_702 - credit)
            );
            // The city gives no credit for it.
            assert_eq!(dollars::<city::IncomeTax>(&worker), Money::dollars(1_895));
            assert_eq!(worker.eval::<needs::It112r>(), Ok(credit > 0));
            let (over, due) = (
                dollars_there::<other_state::Overpaid>(&worker),
                dollars_there::<other_state::BalanceDue>(&worker),
            );
            assert_eq!(over, Money::dollars((900 - tax).max(0)));
            assert_eq!(due, Money::dollars((tax - 900).max(0)));
        }
    }
}

#[test]
fn a_state_that_charged_no_tax_changes_nothing() {
    let worker = with_state(city_worker(2025), "s2", State::NH, Money::ZERO);
    assert_eq!(
        worker.blocked::<Refund>(),
        ["facts.had_other_state_tax of return/r1"]
    );
    let none = worker.set::<HadOtherStateTax>(false);
    assert_eq!(dollars::<TaxAfterCredits>(&none), Money::dollars(2_702));
    // Nobody is asked about it if every form is from New York.
    assert!(city_worker(2025).blocked::<Refund>().is_empty());
}

#[test]
fn only_the_state_that_charged_tax_is_compared_with_box_1() {
    let both = taxed_in_new_jersey(city_worker(2025), 60_000, 700);
    let both = with_state(both, "s3", State::CT, Money::ZERO)
        .set_on::<states::Wages>("w2s.states/w1/s3", Money::dollars(60_000));
    assert!(both.blocked::<Refund>().is_empty());
}

#[test]
fn adjustments_that_the_other_state_allowed_lower_its_share() {
    let worker = taxed_in_new_jersey(city_worker(2025), 30_000, 2_000)
        .set::<us::TotalAdjustments>(Money::dollars(1_000));
    assert_eq!(
        worker.blocked::<ResidentCredit>(),
        ["facts.other_states.adjustments of other_states/s2"]
    );
    let worker = worker.set_on::<elsewhere::Adjustments>("other_states/s2", Money::dollars(400));
    assert_eq!(
        dollars_there::<other_state::Income>(&worker),
        Money::dollars(29_600)
    );
}

#[test]
fn each_state_has_a_credit_of_its_own() {
    for year in YEARS {
        // New Jersey: 15,000 / 60,120 = 0.2495, and 2,702 x 0.2495 = 674.15, which is under its tax.
        // Connecticut: 30,000 is 0.4990, or 1,348, which is over its tax. So room that one leaves
        // can't go to the other.
        let one = taxed_in(city_worker(year), "s2", State::NJ, 15_000, 900);
        assert_eq!(dollars::<ResidentCredit>(&one), Money::dollars(674));
        let two = taxed_in(one, "s3", State::CT, 30_000, 500);
        assert_eq!(dollars::<other_states::Total>(&two), Money::dollars(1_174));
        assert_eq!(dollars::<ResidentCredit>(&two), Money::dollars(1_174));
        assert_eq!(
            dollars_there::<other_state::FromTheRest>(&two),
            Money::dollars(500)
        );
        let three = taxed_in(two, "s4", State::WV, 15_000, 10);
        assert_eq!(dollars::<ResidentCredit>(&three), Money::dollars(1_184));
        assert!(three.blocked::<Refund>().is_empty());
    }
}

#[test]
fn states_that_taxed_the_same_pay_or_are_listed_twice_stop_the_return() {
    let stopped = [gap("unhandled.other_state")];
    let with = |state, pay| {
        let one = taxed_in(city_worker(2025), "s2", State::NJ, 30_000, 700);
        taxed_in(one, "s3", state, pay, 700)
    };
    // Box 1 is 60,000.
    assert!(with(State::CT, 30_000).blocked::<Refund>().is_empty());
    assert_eq!(with(State::CT, 30_001).blocked::<Refund>(), stopped);
    assert_eq!(with(State::NJ, 10_000).blocked::<Refund>(), stopped);
    // Other pay can hide that two states taxed the same. Then the W-2 shows it, if both took tax.
    for (withheld, twice) in [(0, false), (1, true)] {
        let scenario = with_w2(city_worker(2025), "w2", Money::dollars(50_000), Money::ZERO);
        let scenario = taxed_in(scenario, "s2", State::NJ, 50_000, 700);
        let scenario = taxed_in(scenario, "s3", State::CT, 50_000, 700)
            .set_on::<states::Withheld>("w2s.states/w1/s3", Money::dollars(withheld));
        assert_eq!(scenario.eval_on::<w2::TaxedTwice>("w2s/w1"), Ok(twice));
        assert_eq!(scenario.eval::<other_states::Overlap>(), Ok(twice));
    }
}

#[test]
fn cents_in_each_states_pay_are_added_before_rounding() {
    let pay = |cents: i64| Money::cents(3_000_000 + cents);
    let with = |second| {
        let one = taxed_in(city_worker(2025), "s2", State::NJ, 30_000, 700);
        taxed_in(one, "s3", State::CT, 30_000, 700)
            .set_on::<elsewhere::Pay>("other_states/s2", pay(25))
            .set_on::<elsewhere::Pay>("other_states/s3", pay(second))
            .eval::<other_states::Overlap>()
    };
    // Box 1 is 60,000.
    assert_eq!(with(24), Ok(false));
    assert_eq!(with(25), Ok(true));
}

#[test]
fn adjustments_are_asked_before_the_list_is_finished() {
    let entry = "other_states/s2";
    let worker = with_state(city_worker(2025), "s2", State::NJ, Money::ZERO)
        .set::<us::TotalAdjustments>(Money::dollars(1_000))
        .set::<HadOtherStateTax>(true)
        .add(entry)
        .set_on::<elsewhere::Owner>(entry, EntityId::new("p1").unwrap());
    let asked = worker.blocked::<ResidentCredit>();
    let adjustments = "facts.other_states.adjustments of other_states/s2".to_owned();
    assert!(asked.contains(&adjustments), "{asked:?}");
}

#[test]
fn a_yes_without_any_state_listed_stops_the_return() {
    let worker = with_state(city_worker(2025), "s2", State::NJ, Money::ZERO)
        .set_on::<states::Wages>("w2s.states/w1/s2", Money::dollars(30_000))
        .set::<HadOtherStateTax>(true)
        .set::<elsewhere::Complete>(true);
    assert_eq!(worker.blocked::<Refund>(), [gap("unhandled.other_state")]);
}

#[test]
fn every_state_that_charged_tax_must_be_listed() {
    let worker = with_state(city_worker(2025), "s2", State::NJ, Money::ZERO)
        .set_on::<states::Wages>("w2s.states/w1/s2", Money::dollars(30_000))
        .set::<HadOtherStateTax>(true);
    assert_eq!(
        worker.blocked::<ResidentCredit>(),
        ["facts.other_states.complete of household"]
    );
}

#[test]
fn unusual_tax_elsewhere_stops_the_return() {
    let usual = || taxed_in_new_jersey(city_worker(2025), 30_000, 700);
    let stopped = [gap("unhandled.other_state")];
    assert!(usual().blocked::<Refund>().is_empty());
    for scenario in [
        usual().set_on::<elsewhere::IsUnusual>("other_states/s2", true),
        usual().set_on::<elsewhere::State>("other_states/s2", State::NY),
        // Box 1 is 60,000.
        usual().set_on::<elsewhere::Pay>("other_states/s2", Money::dollars(60_001)),
        usual().set_on::<states::Wages>("w2s.states/w1/s2", Money::dollars(60_001)),
    ] {
        assert_eq!(scenario.blocked::<Refund>(), stopped);
    }
    for scenario in [
        usual().set_on::<elsewhere::Pay>("other_states/s2", Money::dollars(60_000)),
        usual().set_on::<states::Wages>("w2s.states/w1/s2", Money::dollars(60_000)),
    ] {
        assert!(scenario.blocked::<Refund>().is_empty());
    }
}

#[test]
fn forms_that_stop_the_return() {
    let dollar = Money::dollars(1);
    stops(
        |s| with_place(s, "l2", TaxPlace::Yonkers, dollar),
        "unhandled.yonkers",
    );
    let unemployed = |s| with_unemployment(s, "u1", dollar);
    let usual = city_worker(2025);
    let before = dollars::<StateWithheld>(&usual);
    let withheld = unemployed(usual)
        .set_on::<unemployment_forms::StateWithheld>("unemployment_forms/u1", dollar);
    assert!(withheld.blocked::<Refund>().is_empty());
    assert_eq!(dollars::<StateWithheld>(&withheld) - before, dollar);
    stops(
        |s| unemployed(s).set_on::<unemployment_forms::State>("unemployment_forms/u1", State::NJ),
        "unhandled.other_state",
    );
    stops(
        |s| s.set_on::<interest_forms::StateWithheld>("interest_forms/i1", dollar),
        "unhandled.withheld_on_1099s",
    );
    let with = |scenario: Scenario, kind| {
        let about = "w2s.other/w1/o1";
        scenario
            .add(about)
            .set_on::<other::Kind>(about, kind)
            .set_on::<other::Amount>(about, Money::dollars(1))
    };
    for kind in [Box14Kind::PublicPension414h, Box14Kind::FlexibleBenefits125] {
        stops(|s| with(s, kind), "unhandled.added_back");
    }
    let dues = with(city_worker(2025), Box14Kind::UnionDues);
    assert!(dues.blocked::<Refund>().is_empty());
}

/// The tax for a New York AGI, with the standard deduction of $8,000.
fn tax_at(year: u16, agi: i64) -> (Money, Money) {
    let scenario = city_worker(year).set::<Agi>(Money::dollars(agi));
    assert!(scenario.blocked::<Refund>().is_empty());
    (
        dollars::<RecapturedBenefit>(&scenario),
        dollars::<IncomeTax>(&scenario),
    )
}

// Each is worked line by line from tax computation worksheets 7 to 11.
#[test]
fn higher_incomes() {
    for year in YEARS {
        for (agi, recaptured, tax) in [
            // At the threshold only the schedule applies: 4,271 + 6% of 19,000 = 5,411.
            (107_650, 0, 5_411),
            // Worksheet 7. Line 3 is 6% of 99,651 = 5,979, line 4 is 5,411 and line 5 is 568.
            // Line 7 rounds 0.00002 to 0, and 1/10,000 needs an excess of at least $2.50.
            (107_651, 0, 5_411),
            // 568 x 0.5 = 284. Line 4: 4,271 + 6% of 44,000 = 6,911. 6% of 124,650 = 7,479.
            (132_650, 284, 7_195),
            // 0.99998 rounds to 1. 6% of 149,649 = 8,979.
            (157_649, 568, 8_979),
            // 6% of 149,650 = 8,979.
            (157_650, 568, 8_979),
            // The last dollar of worksheet 7: 6% of 215,400 = 12,924.
            (223_400, 568, 12_924),
            // Worksheet 8. 8,001 / 50,000 = 0.1600, and 1,831 x 0.16 = 292.96.
            (223_401, 861, 13_217),
            // From $265,400 all of it: 12,356 + 6.85% of 42,000 = 15,233, plus 568 + 1,831.
            (265_400, 2_399, 17_632),
            // The last dollar of worksheet 8: 71,413 + 2,399, where 71,413 is
            // 12,356 + 6.85% of 862,150 = 71,413.28.
            (1_085_550, 2_399, 73_812),
            // Worksheet 9. 8,001 / 50,000 = 0.1600, and 30,172 x 0.16 = 4,827.52.
            (1_085_551, 7_227, 78_640),
            // 9.65% of 3,922,450 = 378,516.43, and 71,413 more is 449,929.
            (5_008_000, 32_571, 482_500),
            // Worksheet 10. 32,500 x 0.16 = 5,200.
            (5_008_001, 37_771, 487_700),
            // 10.3% of 19,992,000 = 2,059,176, and 449,929 more is 2,509,105.
            (25_000_000, 65_071, 2_574_176),
            // Worksheet 11: 10.9% of 24,992,001 = 2,724,128.11.
            (25_000_001, 215_023, 2_724_128),
        ] {
            let found = tax_at(year, agi);
            let expected = (Money::dollars(recaptured), Money::dollars(tax));
            assert_eq!(found, expected, "{year} {agi}");
        }
    }
}

/// A couple in the city, for a New York AGI. Their standard deduction is $16,050.
pub fn city_couple(year: u16) -> Scenario {
    let couple = married(city_worker(year));
    let about = "person/p2";
    couple
        .set_on::<HomeState>(about, facts::HomeState::NY)
        .set_on::<new_york_person::CityResidence>(about, CityResidence::AllYear)
        .set_on::<new_york_person::HadYonkersTies>(about, false)
}

// Each is worked line by line from tax computation worksheets 1 to 6.
#[test]
fn higher_incomes_of_couples() {
    for year in YEARS {
        for (agi, recaptured, tax) in [
            // Only the schedule: 1,202 + 5.5% of 63,700 = 4,705.50.
            (107_650, 0, 4_706),
            // Worksheet 1. 5.5% of 116,600 = 6,413, and 1,202 + 5.5% of 88,700 = 6,080.50, which
            // is 6,081. Their difference is 332, and half of it is 166.
            (132_650, 166, 6_247),
            // 5.5% of 141,600 = 7,788. The schedule gives 1,202 + 6,253.50 = 7,456.
            (157_650, 332, 7_788),
            // The last dollar of worksheet 1: 5.5% of 161,550 = 8,885.25. The schedule gives
            // 8,552.75.
            (177_600, 332, 8_885),
            // Worksheet 2. 16,051 / 50,000 = 0.3210. 807 x 0.321 = 259.05, plus 333.
            (177_601, 592, 9_145),
            // The last dollar of worksheet 2: 8,553 + 6% of 161,650 = 18,252.
            (339_250, 1_140, 19_392),
            // Worksheet 3. 2,747 x 0.321 = 881.79, plus 1,140.
            (339_251, 2_022, 20_274),
            // The last dollar of worksheet 3: 18,252 + 6.85% of 1,832,150 = 143,754.28.
            (2_171_400, 3_887, 147_641),
            // Worksheet 4. 60,350 x 0.321 = 19,372.35, plus 3,887.
            (2_171_401, 23_259, 167_013),
        ] {
            let scenario = city_couple(year).set::<Agi>(Money::dollars(agi));
            let found = (
                dollars::<RecapturedBenefit>(&scenario),
                dollars::<IncomeTax>(&scenario),
            );
            let expected = (Money::dollars(recaptured), Money::dollars(tax));
            assert_eq!(found, expected, "{year} {agi}");
        }
        for (agi, tax) in [
            // The last dollar of worksheet 4: 418,263 + 3,887 + 60,350.
            (5_016_050, 482_500),
            // Worksheet 5. 32,500 x 0.321 = 10,432.50, plus 64,237, plus 418,263.
            (5_016_051, 492_933),
            // Worksheet 6: 10.9% of 24,983,951.
            (25_000_001, 2_723_251),
        ] {
            let scenario = city_couple(year).set::<Agi>(Money::dollars(agi));
            assert_eq!(
                dollars::<IncomeTax>(&scenario),
                Money::dollars(tax),
                "{agi}"
            );
        }
    }
}

#[test]
fn couples_have_their_own_credits() {
    for year in YEARS {
        // Tables 2 and 5, in the column for two people.
        for (agi, state, city) in [
            (-100, 105, 60),
            (5_000, 105, 60),
            (5_001, 90, 60),
            (6_000, 90, 60),
            (6_001, 80, 60),
            (7_000, 80, 60),
            (7_001, 75, 60),
            (15_000, 75, 60),
            (15_001, 75, 50),
            (17_500, 75, 50),
            (17_501, 75, 30),
            (20_000, 75, 30),
            (20_001, 70, 20),
            (22_000, 70, 20),
            (22_001, 60, 20),
            (22_500, 60, 20),
            (22_501, 60, 0),
            (25_000, 60, 0),
            (25_001, 45, 0),
            (28_000, 45, 0),
            (28_001, 25, 0),
            (32_000, 25, 0),
            (32_001, 0, 0),
        ] {
            let scenario = city_couple(year)
                .set::<us::Agi>(Money::dollars(agi))
                .set::<new_york::HasBuildAmericaInterest>(false);
            let found = (
                dollars::<HouseholdCredit>(&scenario),
                dollars::<city::HouseholdCredit>(&scenario),
            );
            let expected = (Money::dollars(state), Money::dollars(city));
            assert_eq!(found, expected, "{agi}");
        }
    }
    let couple = city_couple(2025);
    assert_eq!(
        dollars::<StandardDeduction>(&couple),
        Money::dollars(16_050)
    );
    assert_eq!(dollars::<city::SchoolCredit>(&couple), Money::dollars(125));
    assert!(couple.blocked::<Refund>().is_empty());
}

#[test]
fn a_couple_with_one_city_resident() {
    let mixed = city_couple(2025)
        .set_on::<new_york_person::CityResidence>("person/p2", CityResidence::No)
        .set_on::<new_york_person::HasCityLivingQuarters>("person/p2", false);
    assert_eq!(
        mixed.blocked::<Refund>(),
        [gap("unhandled.mixed_city_residence")]
    );
}

#[test]
fn dividends_from_us_bonds() {
    let about = "dividend_forms/d1";
    let plain = with_dividends(city_worker(2025), "d1");
    // Nobody is asked without any dividends.
    assert!(plain.blocked::<Refund>().is_empty());
    let some = plain.set_on::<dividend_forms::Ordinary>(about, Money::dollars(1));
    assert_eq!(
        some.blocked::<Refund>(),
        ["facts.new_york.has_bond_fund_dividends of return/r1"]
    );
    let taxed = some
        .clone()
        .set::<facts::new_york::HasBondFundDividends>(false);
    assert!(taxed.blocked::<Refund>().is_empty());
    let bonds = some.set::<facts::new_york::HasBondFundDividends>(true);
    assert_eq!(
        bonds.blocked::<Refund>(),
        ["facts.new_york.bond_fund_dividends of return/r1"]
    );
    let withheld = taxed.set_on::<dividend_forms::StateWithheld>(about, Money::dollars(1));
    assert_eq!(
        withheld.blocked::<Refund>(),
        [gap("unhandled.withheld_on_1099s")]
    );
}

#[test]
fn new_york_does_not_tax_dividends_from_us_bonds() {
    for year in YEARS {
        let about = "dividend_forms/d1";
        let with = |from_bonds: i64| {
            let scenario = with_interest(city_worker(year), "i9", Money::ZERO, Money::cents(1_050));
            with_dividends(scenario, "d1")
                .set_on::<dividend_forms::Ordinary>(about, Money::cents(50_000))
                .set::<facts::new_york::HasBondFundDividends>(true)
                .set::<facts::new_york::BondFundDividends>(Money::cents(from_bonds))
        };
        // The cents are added first: 10.50 and 200.50 are 211, though each alone rounds up.
        for (from_bonds, part, all) in [(0, 0, 11), (20_049, 200, 211), (20_050, 201, 211)] {
            let scenario = with(from_bonds);
            assert_eq!(
                dollars::<BondFundDividends>(&scenario),
                Money::dollars(part)
            );
            assert_eq!(dollars::<UsBondIncome>(&scenario), Money::dollars(all));
            assert_eq!(
                dollars::<Agi>(&with(0)) - dollars::<Agi>(&scenario),
                Money::dollars(all - 11)
            );
        }
        for (from_bonds, stops) in [(49_900, false), (50_000, false), (50_001, true)] {
            let stop = [gap("unhandled.bond_fund_dividends")];
            assert_eq!(with(from_bonds).blocked::<Refund>() == stop, stops);
        }
    }
}

#[test]
fn what_stops_the_federal_return_stops_this_one() {
    for change in [
        city_worker(2025).set::<facts::HasOtherIncome>(true),
        with_deduction(
            city_worker(2025),
            "d1",
            facts::DeductionKind::SomethingElse,
            Money::dollars(1),
        ),
        city_worker(2025).set::<FilingStatus>(FilingStatus::HeadOfHousehold),
        city_worker(2025)
            .set::<facts::person::CanBeClaimed>(true)
            .set::<facts::HasDependents>(true),
        city_worker(2025).set::<facts::person::NonresidentAlien>(true),
        city_worker(2025).set::<facts::person::HadChurchPay>(true),
        // The IRS refused the earned income credit before.
        city_worker(2025)
            .set::<us::PossibleEarnedIncomeCredit>(Money::dollars(300))
            .set::<us::BarredFromEarnedIncomeCredit>(false)
            .set::<facts::LostEarnedIncomeCredit>(true),
    ] {
        assert!(!change.blocked::<us::Refund>().is_empty());
        assert!(!change.blocked::<Refund>().is_empty());
    }
}

#[test]
fn payments_made_directly() {
    for year in YEARS {
        let usual = city_worker(year);
        assert_eq!(usual.eval::<EstimatedPayments>(), Ok(Money::ZERO));
        let paid = usual
            .set::<facts::MadeOtherPayments>(true)
            .set::<facts::new_york::Payments>(Money::cents(50_050));
        assert_eq!(paid.eval::<EstimatedPayments>(), Ok(Money::dollars(501)));
        assert_eq!(
            paid.eval::<TotalPayments>().unwrap(),
            city_worker(year).eval::<TotalPayments>().unwrap() + Money::dollars(501)
        );
        let asked = city_worker(year)
            .set::<facts::MadeOtherPayments>(true)
            .blocked::<Refund>();
        assert_eq!(asked, ["facts.new_york.payments of return/r1"]);
    }
}

#[test]
fn nothing_is_assumed() {
    let blocked = worker(2025).blocked::<Refund>();
    for fact in [
        "facts.new_york.owes_use_tax of return/r1",
        "facts.person.home_state of person/p1",
        "facts.new_york_person.city_residence of person/p1",
    ] {
        assert!(
            blocked.iter().any(|line| line == fact),
            "{fact}: {blocked:?}"
        );
    }
}

mod families;

#[test]
fn someone_who_can_be_claimed_has_a_smaller_deduction_and_no_credits() {
    for year in YEARS {
        let claimed = city_worker(year).set::<facts::person::CanBeClaimed>(true);
        assert_eq!(
            claimed.eval::<StandardDeduction>(),
            Ok(Money::dollars(3_100))
        );
        assert_eq!(claimed.eval::<HouseholdCredit>(), Ok(Money::ZERO));
        assert_eq!(claimed.eval::<city::HouseholdCredit>(), Ok(Money::ZERO));
        assert_eq!(claimed.eval::<city::SchoolCredit>(), Ok(Money::ZERO));
        assert_eq!(
            claimed.eval::<city::SchoolCreditRateReduction>(),
            Ok(Money::ZERO)
        );
        assert!(city_worker(year).eval::<city::SchoolCredit>().unwrap() > Money::ZERO);
        assert!(claimed.blocked::<Refund>().is_empty());
    }
}
