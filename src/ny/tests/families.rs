//! Tests of what New York gives for dependents. Every person here is invented.

use super::*;
use crate::engine::Date;
use crate::facts::{Relationship, dependent as child, dependents};
use crate::ny::child_credit_parts as parts;

fn born(year: u16, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap()
}

fn with_child(scenario: Scenario, name: &str, birth: Date) -> Scenario {
    let about = &format!("dependent/{name}");
    scenario
        .add(about)
        .set_on::<Relationship>(about, Relationship::Stepdaughter)
        .set_on::<child::BirthDate>(about, birth)
        .set_on::<child::LivedWithYouAllYear>(about, true)
        .set_on::<child::Special>(about, false)
        .set_on::<child::SsnValidForWork>(about, true)
}

/// Someone in the city with this status and these wages, who has dependents but hasn't added any.
fn parent(year: u16, status: FilingStatus, wages: i64) -> Scenario {
    let one = with_w2(filer(year), "w1", Money::dollars(wages), Money::ZERO);
    let one = new_yorker(one, true);
    let adults = match status {
        FilingStatus::MarriedJoint => {
            let spouse = "person/p2";
            married(one)
                .set_on::<HomeState>(spouse, facts::HomeState::NY)
                .set_on::<new_york_person::CityResidence>(spouse, CityResidence::AllYear)
                .set_on::<new_york_person::HasCityLivingQuarters>(spouse, false)
                .set_on::<new_york_person::HadYonkersTies>(spouse, false)
        }
        FilingStatus::HeadOfHousehold => one
            .set::<FilingStatus>(status)
            .set::<facts::MarriedOrRecentlyWidowed>(false),
        _ => one,
    };
    adults
        .set::<facts::PaidOverHalfOfHome>(status == FilingStatus::HeadOfHousehold)
        .set::<facts::HasDependents>(true)
        .set::<facts::HasUnlistedChild>(false)
        .set::<facts::HadLateNumber>(false)
        .set::<facts::LostChildCredits>(false)
        .set::<facts::LostEarnedIncomeCredit>(false)
        .set::<facts::IsAnothersQualifyingChild>(false)
        .set::<dependents::Complete>(true)
}

/// The same person with this many children who are 5.
fn family(year: u16, status: FilingStatus, wages: i64, children: u16) -> Scenario {
    (0..children).fold(parent(year, status, wages), |scenario, n| {
        with_child(scenario, &format!("d{n}"), born(year - 5, 3, 1))
    })
}

const JOINT: FilingStatus = FilingStatus::MarriedJoint;
const HEAD: FilingStatus = FilingStatus::HeadOfHousehold;

#[test]
fn each_dependent_lowers_taxable_income() {
    for year in YEARS {
        for (status, adults) in [(FilingStatus::Single, 1), (JOINT, 2), (HEAD, 1)] {
            for children in [1, 3, 8] {
                let home = family(year, status, 90_000, children);
                assert_eq!(home.eval::<Dependents>(), Ok(u32::from(children)));
                let size = adults + u32::from(children);
                assert_eq!(home.eval::<FamilySize>(), Ok(size));
                let less = dollars::<IncomeAfterDeduction>(&home) - dollars::<TaxableIncome>(&home);
                assert_eq!(less, Money::dollars(1_000 * i64::from(children)));
            }
        }
    }
}

// Household credit tables 2 and 5: columns 2, 3, 7 and "over 7". A single filer uses 1 and 4.
#[test]
fn the_household_credits_grow_with_the_family() {
    for year in YEARS {
        for (status, children, agi, state, in_city) in [
            (HEAD, 1, 5_000, 105, 60),
            (HEAD, 2, 5_001, 105, 90),
            (JOINT, 1, 7_001, 90, 90),
            (JOINT, 5, 20_000, 150, 105),
            (JOINT, 5, 20_001, 120, 70),
            (JOINT, 7, 22_500, 130, 90),
            (JOINT, 7, 22_501, 130, 0),
            (HEAD, 1, 25_000, 60, 0),
            (HEAD, 2, 28_000, 50, 0),
            (JOINT, 1, 32_000, 30, 0),
            (JOINT, 1, 32_001, 0, 0),
            (FilingStatus::Single, 3, 10_000, 45, 15),
        ] {
            let home = family(year, status, 90_000, children).set::<us::Agi>(Money::dollars(agi));
            let about = format!("{year} {status:?} {children} {agi}");
            assert_eq!(
                dollars::<HouseholdCredit>(&home),
                Money::dollars(state),
                "{about}"
            );
            assert_eq!(
                dollars::<city::HouseholdCredit>(&home),
                Money::dollars(in_city),
                "{about}"
            );
        }
    }
}

#[test]
fn children_count_until_they_turn_17() {
    for year in YEARS {
        let aged = |birth| with_child(parent(year, JOINT, 90_000), "d1", birth);
        for (birth, counts) in [
            (born(year - 17, 12, 31), 0),
            (born(year - 16, 1, 1), 1),
            (born(year, 12, 31), 1),
        ] {
            let home = aged(birth);
            assert_eq!(home.eval::<parts::Children>(), Ok(counts), "{birth:?}");
            assert_eq!(home.eval::<needs::It213>(), Ok(counts > 0));
        }
        // The instructions only say what happens if the number isn't valid for work until 2024.
        let number = |age| {
            aged(born(year - age, 1, 1)).set_on::<child::SsnValidForWork>("dependent/d1", false)
        };
        if year < 2025 {
            assert_eq!(number(5).eval::<parts::Children>(), Ok(1));
        } else {
            let gap = "unsupported ny.unhandled.unclear_child_number of return/r1".to_owned();
            assert_eq!(number(5).blocked::<ChildCredit>(), [gap]);
        }
        assert_eq!(number(17).eval::<parts::Children>(), Ok(0));
    }
}

#[test]
fn the_child_credit_for_2025() {
    let with = |status, agi| {
        let home = with_child(parent(2025, status, 90_000), "d1", born(2022, 1, 1));
        with_child(home, "d2", born(2021, 12, 31)).set::<us::Agi>(Money::dollars(agi))
    };
    for (status, agi, credit) in [
        (JOINT, 0, 1_330),
        (JOINT, 110_999, 1_330),
        // 1,000 x 1.65% = 16.50, which rounds up to 17.
        (JOINT, 111_000, 1_313),
        (JOINT, 112_999, 1_297),
        (HEAD, 75_999, 1_330),
        (HEAD, 77_000, 1_297),
        (HEAD, 155_000, 10),
        (HEAD, 156_000, 0),
    ] {
        let home = with(status, agi);
        assert_eq!(
            dollars::<ChildCredit>(&home),
            Money::dollars(credit),
            "{agi}"
        );
    }
    let home = with(JOINT, 90_000);
    assert_eq!(home.eval::<parts::Under4>(), Ok(1));
    assert_eq!(home.eval::<parts::From4>(), Ok(1));
}

// Until 2024 it is 33% of $1,000 for each child, less 5% of each $1,000 over the limit, or $100
// for each child if income is within the limit.
#[test]
fn the_child_credit_until_2024() {
    for year in 2023..=2024 {
        for (status, children, agi, credit) in [
            (JOINT, 2, 110_000, 660),
            // 1,000 x 5% = 50. 1,950 x 33% = 643.50.
            (JOINT, 2, 110_001, 644),
            (JOINT, 2, 111_000, 644),
            // 7,000 x 5% = 350. 1,650 x 33% = 544.50.
            (JOINT, 2, 116_425, 545),
            (HEAD, 1, 75_000, 330),
            (HEAD, 1, 94_000, 17),
            (HEAD, 1, 95_000, 0),
        ] {
            let home = family(year, status, 90_000, children)
                .set::<us::Agi>(Money::dollars(agi))
                .set::<us::TaxForChildCredits>(Money::dollars(9_000));
            assert_eq!(
                dollars::<ChildCredit>(&home),
                Money::dollars(credit),
                "{agi}"
            );
        }
    }
}

// Worksheet B, for people whose tax is less than the old credit.
#[test]
fn the_old_credit_without_enough_tax() {
    for year in 2023..=2024 {
        for (children, wages, payroll_tax, refunded) in [
            (1, 3_000, 5_000, 0),
            (1, 4_000, 5_000, 150),
            (2, 10_000, 5_000, 1_050),
            (3, 10_000, 900, 1_050),
            (3, 10_000, 1_200, 1_200),
            (3, 10_000, 5_000, 3_000),
            (3, 40_000, 0, 3_000),
        ] {
            let home = family(year, HEAD, wages, children)
                .set::<us::TaxForChildCredits>(Money::ZERO)
                .set::<parts::ClaimedFederalCredit>(true)
                .set::<us::PayrollTaxOverCredits>(Money::dollars(payroll_tax));
            assert_eq!(
                dollars::<parts::OldRefundedCredit>(&home),
                Money::dollars(refunded),
                "{children} {wages} {payroll_tax}"
            );
        }
    }
}

// Form IT-213, line 2. The credit for other dependents is never refunded.
#[test]
fn without_a_federal_credit_there_is_a_fixed_amount() {
    for year in 2023..=2024 {
        let home = |valid| {
            family(year, HEAD, 10_000, 1).set_on::<child::SsnValidForWork>("dependent/d0", valid)
        };
        assert_eq!(home(false).eval::<parts::ClaimedFederalCredit>(), Ok(false));
        assert_eq!(dollars::<ChildCredit>(&home(false)), Money::dollars(100));
        // 15% of 7,000 is refunded, but no more than 1,000.
        assert_eq!(home(true).eval::<parts::ClaimedFederalCredit>(), Ok(true));
        assert_eq!(dollars::<ChildCredit>(&home(true)), Money::dollars(330));
    }
}

#[test]
fn federal_stops_for_families_stop_this_return_too() {
    for year in YEARS {
        let home = || family(year, JOINT, 90_000, 1);
        assert_eq!(home().blocked::<Refund>(), Vec::<String>::new());
        let wrong_status = family(year, FilingStatus::Single, 90_000, 1)
            .set::<facts::PaidOverHalfOfHome>(true)
            .set::<facts::MarriedOrRecentlyWidowed>(false);
        for (scenario, name) in [
            (
                home().set_on::<child::Special>("dependent/d0", true),
                "dependents",
            ),
            (home().set::<facts::HadLateNumber>(true), "late_number"),
            (wrong_status, "single_with_children"),
        ] {
            let gap = format!("unsupported us.unhandled.{name} of return/r1");
            assert!(scenario.blocked::<Refund>().contains(&gap), "{name}");
        }
    }
}
