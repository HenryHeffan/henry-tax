//! Every amount here is invented.

use super::*;
use crate::engine::Date;
use crate::facts::FilingStatus;
use crate::scenario::Scenario;

const YEARS: [u16; 3] = [2023, 2024, 2025];

#[test]
fn the_limit_grows_until_the_fifth_child() {
    for year in YEARS {
        for (children, most) in [
            (1, 3_000),
            (2, 6_000),
            (3, 7_500),
            (4, 8_500),
            (5, 9_000),
            (8, 9_000),
        ] {
            for over in [-1, 0, 1] {
                let limited = Scenario::new(year)
                    .set::<CareCosts>(Money::dollars(most + over))
                    .set::<us::ChildrenInCare>(children)
                    .set::<us::CareBenefits>(Money::ZERO)
                    .eval::<LimitedCareCosts>();
                assert_eq!(limited, Ok(Money::dollars(most + over.min(0))));
            }
        }
    }
}

#[test]
fn an_employers_benefits_lower_the_limit() {
    for year in YEARS {
        for (children, benefits, counted) in [
            (1, 2_999, 1),
            (1, 3_000, 0),
            (1, 3_001, 0),
            (3, 5_000, 2_500),
            (5, 5_000, 4_000),
        ] {
            let limited = Scenario::new(year)
                .set::<CareCosts>(Money::dollars(9_500))
                .set::<us::ChildrenInCare>(children)
                .set::<us::CareBenefits>(Money::dollars(benefits))
                .eval::<LimitedCareCosts>();
            assert_eq!(limited, Ok(Money::dollars(counted)));
        }
    }
}

#[test]
fn the_share_depends_on_new_york_income() {
    for year in YEARS {
        for (agi, thousandths) in [
            (-500, 1_100),
            (0, 1_100),
            (25_000, 1_100),
            (25_001, 1_099),
            (25_200, 1_099),
            (25_201, 1_098),
            (40_000, 1_001),
            (40_001, 1_000),
            (50_000, 1_000),
            (50_001, 1_162),
            (55_000, 863),
            (55_001, 927),
            (56_000, 872),
            (56_001, 859),
            (60_000, 601),
            (60_001, 1_070),
            (65_000, 476),
            (65_001, 600),
            (150_000, 600),
            (150_001, 200),
        ] {
            let rate = Scenario::new(year)
                .set::<Agi>(Money::dollars(agi))
                .eval::<CareCreditRate>();
            assert_eq!(rate, Ok(Rate::billionths(thousandths * 1_000_000)), "{agi}");
        }
    }
}

// The law gives the middle part as a share that falls evenly. Each printed row is within a hundredth
// of the last, so a misread row would stand out.
#[test]
fn no_row_of_the_tables_stands_out() {
    for year in YEARS {
        let rate = |agi: i64| {
            let agi = Scenario::new(year).set::<Agi>(Money::dollars(agi));
            (Money::dollars(1_000) * agi.eval::<CareCreditRate>().unwrap())
                .round(RoundTo::Cent, Rounding::HalfUp)
        };
        for (from, to, least, most) in [
            (25_001, 40_001, 1, 2),
            (50_001, 55_000, 11, 13),
            (55_001, 60_000, 12, 15),
            (60_001, 65_000, 22, 27),
        ] {
            let mut agi = from;
            while agi + 200 <= to {
                let step = rate(agi) - rate(agi + 200);
                assert!(
                    step >= Money::dollars(least) && step <= Money::dollars(most),
                    "{agi} in {year}: {step}"
                );
                agi += 200;
            }
        }
    }
}

/// A city resident with $1,000 of the state's credit, for two children who each cost $2,000.
fn in_the_city(year: u16, agi: i64, born: Date) -> Scenario {
    let mut scenario = Scenario::new(year)
        .set::<Resident>(true)
        .set::<us::Agi>(Money::dollars(agi))
        .set::<us::TaxableInterest>(Money::ZERO)
        .set::<CareCosts>(Money::dollars(4_000))
        .set::<CareCredit>(Money::dollars(1_000));
    for (about, born) in [
        ("dependent/d1", born),
        ("dependent/d2", Date::new(year - 8, 5, 5).unwrap()),
    ] {
        scenario = scenario
            .add(about)
            .set_on::<BirthDate>(about, born)
            .set_on::<us::dependent::CareCostsShown>(about, Money::dollars(2_000));
    }
    scenario.set::<crate::facts::dependents::Complete>(true)
}

#[test]
fn the_city_adds_a_share_for_children_under_4() {
    for year in YEARS {
        // Half of the costs are for the younger child, so this is the table's share of $500.
        for (agi, credit) in [
            (25_000, 375),
            (25_001, 368),
            (25_201, 353),
            (29_800, 23),
            (29_801, 8),
            (30_000, 8),
            (30_001, 0),
        ] {
            let family = in_the_city(year, agi, Date::new(year - 2, 5, 5).unwrap());
            assert_eq!(
                family.eval::<city::CareCredit>(),
                Ok(Money::dollars(credit)),
                "{agi}"
            );
            assert_eq!(
                family.eval::<CareCredits>(),
                Ok(Money::dollars(1_000 + credit))
            );
        }
        // Someone born on January 1 is still 3 on December 31.
        for (born, counted) in [
            (Date::new(year - 4, 12, 31), 0),
            (Date::new(year - 3, 1, 1), 2_000),
        ] {
            let family = in_the_city(year, 20_000, born.unwrap());
            assert_eq!(
                family.eval::<CareCostsUnder4>(),
                Ok(Money::dollars(counted))
            );
        }
        let elsewhere = in_the_city(year, 20_000, Date::new(year - 2, 5, 5).unwrap());
        let elsewhere = elsewhere.set::<Resident>(false);
        assert_eq!(elsewhere.eval::<city::CareCredit>(), Ok(Money::ZERO));
    }
}

#[test]
fn it_does_not_need_any_federal_tax() {
    let scenario = Scenario::new(2025)
        .set::<FilingStatus>(FilingStatus::HeadOfHousehold)
        .set::<us::CareCreditPercent>(35)
        .set::<us::CareCredit>(Money::ZERO)
        .set::<CareCostsThatCount>(Money::dollars(3_000))
        .set::<Agi>(Money::dollars(14_000));
    assert_eq!(scenario.eval::<CareCredit>(), Ok(Money::dollars(1_155)));
}

#[test]
fn neither_spouse_can_have_earned_less() {
    for (second, counted) in [(0, 0), (4_999, 4_999), (5_000, 5_000), (5_001, 5_000)] {
        let couple = Scenario::new(2024)
            .add("person/p2")
            .set::<LimitedCareCosts>(Money::dollars(5_000))
            .set_on::<us::person::EarnedIncomeForCare>("person/p1", Money::dollars(40_000))
            .set_on::<us::person::EarnedIncomeForCare>("person/p2", Money::dollars(second));
        assert_eq!(
            couple.eval::<CareCostsThatCount>(),
            Ok(Money::dollars(counted))
        );
    }
}

#[test]
fn build_america_bonds_are_only_asked_about_if_they_matter() {
    let young = Date::new(2023, 5, 5).unwrap();
    let family = |agi, interest| {
        in_the_city(2025, agi, young).set::<us::TaxableInterest>(Money::dollars(interest))
    };
    let question = ["facts.new_york.has_build_america_interest of return/r1"];
    for (agi, interest, asked) in [
        // The first row of the table has everyone up to 25,000.
        (25_000, 1_000, false),
        (25_001, 1, true),
        (27_500, 50, false),
        (27_500, 101, true),
        (31_000, 999, false),
        // The credit is for 30,000 or less.
        (31_000, 1_000, true),
    ] {
        let blocked = family(agi, interest).blocked::<city::CareCredit>();
        let expected = if asked { &question[..] } else { &[] };
        assert_eq!(blocked, expected, "{agi} with {interest}");
    }
    let some = family(27_500, 2_500);
    let none = some.clone().set::<HasBuildAmericaInterest>(false);
    // 500 at 0.375.
    assert_eq!(none.eval::<city::CareCredit>(), Ok(Money::dollars(188)));
    let some = some.set::<HasBuildAmericaInterest>(true);
    assert_eq!(
        some.blocked::<city::CareCredit>(),
        ["unsupported ny.unhandled.build_america_interest of return/r1"]
    );
    let older = in_the_city(2025, 27_500, Date::new(2020, 5, 5).unwrap());
    let older = older.set::<us::TaxableInterest>(Money::dollars(2_500));
    assert_eq!(older.eval::<city::CareCredit>(), Ok(Money::ZERO));
}
