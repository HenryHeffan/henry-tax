//! Tests of what New York gives for dependents. Every person here is invented.

use super::*;
use crate::engine::Date;
use crate::facts::{Relationship, dependent as child, dependents};
use crate::ny::{child_credit_parts as parts, city_tax_elimination as elimination};

fn born(year: u16, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap()
}

fn with_child(scenario: Scenario, name: &str, birth: Date) -> Scenario {
    let about = &format!("dependent/{name}");
    with_young_child(scenario, name)
        .set_on::<child::BirthDate>(about, birth)
        .set_on::<child::CitizenOrNational>(about, true)
}

/// A child without a birth date, or an answer about citizenship.
fn with_young_child(scenario: Scenario, name: &str) -> Scenario {
    let about = &format!("dependent/{name}");
    scenario
        .add(about)
        .set_on::<Relationship>(about, Relationship::Daughter)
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
        .set::<facts::PaidForCare>(false)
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
        // It doesn't matter whether the number is valid for work.
        let number =
            aged(born(year - 5, 1, 1)).set_on::<child::SsnValidForWork>("dependent/d1", false);
        assert_eq!(number.eval::<parts::Children>(), Ok(1));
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
            (HEAD, 1, 74_999, 330),
            (HEAD, 1, 75_000, 330),
            // 1,000 x 5% = 50. 950 x 33% = 313.50.
            (HEAD, 1, 75_001, 314),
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
            // 15% of 3 is 45 cents, and of 4 is 60.
            (1, 3_003, 5_000, 0),
            (1, 3_004, 5_000, 1),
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

// Form IT-213, line 2. The credit for other dependents is never refunded, so it can come to nothing.
#[test]
fn a_federal_credit_of_zero_is_unclear_if_it_matters() {
    let gap = "unsupported ny.unhandled.unclear_federal_claim of return/r1".to_owned();
    for year in 2023..=2024 {
        let home = |wages, valid| {
            family(year, HEAD, wages, 1).set_on::<child::SsnValidForWork>("dependent/d0", valid)
        };
        // 15% of 2,000 is 300, and 33% of that is 99. 15% of 2,040 is 306, for 101.
        assert_eq!(
            home(5_000, false).eval::<parts::ClaimedFederalCredit>(),
            Ok(false)
        );
        assert_eq!(
            dollars::<ChildCredit>(&home(5_000, false)),
            Money::dollars(100)
        );
        assert_eq!(
            home(5_040, false).blocked::<ChildCredit>(),
            std::slice::from_ref(&gap)
        );
        assert_eq!(
            home(5_040, true).eval::<parts::ClaimedFederalCredit>(),
            Ok(true)
        );
        assert_eq!(
            dollars::<ChildCredit>(&home(5_040, true)),
            Money::dollars(101)
        );
        // With three children the payroll tax can be more than 15% of wages.
        let three = |payroll_tax| {
            (0..3)
                .fold(family(year, HEAD, 5_040, 3), |home, n| {
                    home.set_on::<child::SsnValidForWork>(&format!("dependent/d{n}"), false)
                })
                .set::<us::PayrollTaxOverCredits>(Money::dollars(payroll_tax))
        };
        assert_eq!(dollars::<ChildCredit>(&three(0)), Money::dollars(300));
        assert_eq!(dollars::<ChildCredit>(&three(910)), Money::dollars(300));
        assert_eq!(
            three(911).blocked::<ChildCredit>(),
            std::slice::from_ref(&gap)
        );
    }
}

// The question only comes up when there is a credit to gain.
#[test]
fn a_child_who_is_not_a_citizen_is_unclear_from_2025() {
    let citizen = "facts.dependent.citizen_or_national of dependent/d1".to_owned();
    let gap = "unsupported ny.unhandled.noncitizen_child of return/r1".to_owned();
    let home = |age: u16, agi, answer: Option<bool>| {
        let home = with_young_child(parent(2025, JOINT, 90_000), "d1")
            .set_on::<child::BirthDate>("dependent/d1", born(2025 - age, 1, 1))
            .set::<us::Agi>(Money::dollars(agi));
        match answer {
            Some(answer) => home.set_on::<child::CitizenOrNational>("dependent/d1", answer),
            None => home,
        }
    };
    assert_eq!(home(5, 90_000, Some(false)).blocked::<ChildCredit>(), [gap]);
    assert!(home(5, 90_000, None).blocked::<ChildCredit>()[0].contains(&citizen));
    assert_eq!(dollars::<ChildCredit>(&home(5, 200_000, None)), Money::ZERO);
    assert_eq!(dollars::<ChildCredit>(&home(17, 90_000, None)), Money::ZERO);
    for year in 2023..=2024 {
        let before = with_young_child(parent(year, JOINT, 90_000), "d1")
            .set_on::<child::BirthDate>("dependent/d1", born(year - 5, 1, 1));
        assert_eq!(before.blocked::<Refund>(), Vec::<String>::new());
    }
}

#[test]
fn missing_answers_about_children_are_asked_for() {
    for year in YEARS {
        let asked = |scenario: Scenario, fact: &str| {
            let blocked = scenario.blocked::<Refund>();
            assert!(
                blocked.iter().any(|line| line.contains(fact)),
                "{fact}: {blocked:?}"
            );
        };
        let no_birth_date = with_young_child(parent(year, JOINT, 90_000), "d1");
        asked(no_birth_date, "facts.dependent.birth_date");
        let nothing = parent(year, JOINT, 90_000).add("dependent/d1");
        asked(nothing.clone(), "facts.dependent.special");
        asked(nothing, "facts.dependent.lived_with_you_all_year");
        let unfinished = family(year, JOINT, 90_000, 1).set::<dependents::Complete>(false);
        asked(unfinished, "facts.dependents.complete");
    }
}

// Form IT-270. The income limits are for one dependent, or for the most that the table has.
#[test]
fn the_city_tax_elimination_credit() {
    let home = |status, children, agi| {
        family(2025, status, 45_000, children).set::<us::Agi>(Money::dollars(agi))
    };
    for (status, children, limit) in [
        (HEAD, 1, 31_503),
        (HEAD, 5, 59_928),
        (HEAD, 8, 88_361),
        (HEAD, 9, 88_361),
        (FilingStatus::Single, 2, 36_824),
        (JOINT, 1, 36_789),
        (JOINT, 3, 54_545),
        (JOINT, 7, 91_902),
        (JOINT, 8, 91_902),
    ] {
        for (over, share) in [
            (0, 10_000),
            (1, 9_998),
            (2_500, 5_000),
            (4_999, 2),
            (5_000, 0),
        ] {
            let home = home(status, children, limit + over)
                .set::<city::TaxAfterCredits>(Money::dollars(1_520))
                .set::<city::EarnedIncomeCredit>(Money::dollars(20));
            assert_eq!(
                home.eval::<elimination::IncomeLimit>(),
                Ok(Money::dollars(limit))
            );
            assert_eq!(home.eval::<elimination::Qualifies>(), Ok(true));
            let credit = (1_500 * share + 5_000) / 10_000;
            assert_eq!(
                dollars::<city::TaxEliminationCredit>(&home),
                Money::dollars(credit)
            );
            assert_eq!(home.eval::<needs::It270>(), Ok(credit > 0));
        }
        let over = home(status, children, limit + 5_001);
        assert_eq!(over.eval::<elimination::Qualifies>(), Ok(false));
        assert_eq!(dollars::<city::TaxEliminationCredit>(&over), Money::ZERO);
    }
    let with = |tax, earned_income, investments| {
        let home = home(HEAD, 1, 30_000)
            .set::<city::TaxAfterCredits>(Money::dollars(tax))
            .set::<city::EarnedIncomeCredit>(Money::dollars(earned_income))
            .set::<us::InvestmentIncomeForCredit>(Money::dollars(investments));
        dollars::<city::TaxEliminationCredit>(&home)
    };
    assert_eq!(with(500, 20, 10_000), Money::dollars(480));
    assert_eq!(with(500, 20, 10_001), Money::ZERO);
    assert_eq!(with(500, 500, 0), Money::ZERO);
    assert_eq!(with(500, 501, 0), Money::ZERO);
    assert_eq!(with(0, 0, 0), Money::ZERO);
}

#[test]
fn the_city_tax_elimination_credit_is_for_city_families() {
    let outside =
        family(2025, HEAD, 30_000, 1).set::<new_york_person::CityResidence>(CityResidence::No);
    assert_eq!(dollars::<city::TaxEliminationCredit>(&outside), Money::ZERO);
    let alone = city_worker(2025).set::<us::Agi>(Money::dollars(20_000));
    assert_eq!(dollars::<city::TaxEliminationCredit>(&alone), Money::ZERO);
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
                home()
                    .set_on::<child::Special>("dependent/d0", true)
                    .set_on::<child::OnlySignedRelease>("dependent/d0", false),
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

#[test]
fn a_child_who_lives_with_the_other_parent_is_unclear_until_2024() {
    let on = "dependent/d1";
    for year in 2023..=2025 {
        let claimed = |age: u16| {
            with_child(
                parent(year, FilingStatus::Single, 90_000),
                "d1",
                born(year - age, 1, 1),
            )
            .set::<facts::HasUnlistedChild>(false)
            .set_on::<child::LivedWithYouAllYear>(on, false)
            .set_on::<child::LivedWithYouMostOfYear>(on, false)
            .set_on::<child::OtherParentReleased>(on, true)
            .set_on::<child::SpecialReleased>(on, false)
        };
        if year == 2025 {
            assert_eq!(dollars::<ChildCredit>(&claimed(5)), Money::ZERO);
        } else {
            let gap = "unsupported ny.unhandled.released_child of return/r1".to_owned();
            assert_eq!(claimed(5).blocked::<ChildCredit>(), [gap]);
            // Too old for the credit, so nothing is unclear.
            assert_eq!(dollars::<ChildCredit>(&claimed(17)), Money::ZERO);
        }
    }
}

#[test]
fn a_parent_who_signed_form_8332_gets_the_child_credit_from_2025() {
    let on = "dependent/d1";
    for year in 2023..=2025 {
        let family = with_child(
            parent(year, FilingStatus::Single, 60_000),
            "d1",
            born(year - 5, 1, 1),
        )
        .set::<facts::HasUnlistedChild>(false)
        .set_on::<child::Special>(on, true)
        .set_on::<child::OnlySignedRelease>(on, true);
        let credit = if year == 2025 { 330 } else { 0 };
        assert_eq!(dollars::<ChildCredit>(&family), Money::dollars(credit));
        assert_eq!(family.eval::<Dependents>(), Ok(0));
    }
}

#[test]
fn everyone_in_care_has_to_be_a_dependent_for_a_yes() {
    let on = "dependent/d1";
    for year in 2023..=2025 {
        let both = with_child(
            family(year, FilingStatus::HeadOfHousehold, 90_000, 1),
            "d1",
            born(year - 5, 1, 1),
        );
        assert_eq!(both.eval::<AllInCareAreDependents>(), Ok(true));
        let signed = both
            .set_on::<child::Special>(on, true)
            .set_on::<child::OnlySignedRelease>(on, true);
        assert_eq!(signed.eval::<AllInCareAreDependents>(), Ok(false));
        // One who is too old for it doesn't matter.
        let older = signed.set_on::<child::BirthDate>(on, born(year - 15, 1, 1));
        assert_eq!(older.eval::<AllInCareAreDependents>(), Ok(true));
    }
}
