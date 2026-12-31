use super::*;
use crate::ny::tests::city_worker;
use crate::ny::{TotalPayments, needs};

fn given(federal: i64, agi: i64) -> crate::scenario::Scenario {
    city_worker(2025)
        .set::<us::EarnedIncomeCredit>(Money::dollars(federal))
        .set::<Agi>(Money::dollars(agi))
}

// Form IT-215: 30% of the federal credit, less the household credit that the tax could use.
#[test]
fn the_state_credit() {
    for (federal, tax, household, expected) in [
        (0, 100, 45, 0),
        (600, 100, 45, 135),
        (600, 45, 45, 135),
        (600, 44, 45, 136),
        (600, 0, 45, 180),
        // 30% of 5 is 1.50, which rounds up, and is less than the household credit.
        (5, 100, 1, 1),
        (5, 100, 45, 0),
    ] {
        let scenario = given(federal, 9_000)
            .set::<IncomeTax>(Money::dollars(tax))
            .set::<HouseholdCredit>(Money::dollars(household));
        let found = scenario.eval::<EarnedIncomeCredit>();
        assert_eq!(
            found,
            Ok(Money::dollars(expected)),
            "{federal} {tax} {household}"
        );
    }
}

// Each edge of the NYC EIC rate table, with a federal credit of $10,000 to show every digit of the
// rate. The worksheet takes .00002 off for each dollar over line 2, rounded to four places.
#[test]
fn the_city_rate() {
    for year in 2023..=2025 {
        for (agi, rate) in [
            (-100, 3_000),
            (0, 3_000),
            (4_999, 3_000),
            // .30 - .0000 (from .00002) and .30 - .0001 (from .00006)
            (5_000, 3_000),
            (5_002, 2_999),
            (6_249, 2_750),
            (7_499, 2_500),
            (7_500, 2_500),
            (14_999, 2_500),
            (15_002, 2_499),
            (17_499, 2_000),
            (17_500, 2_000),
            (19_999, 2_000),
            (20_002, 1_999),
            (22_499, 1_500),
            (22_500, 1_500),
            (39_999, 1_500),
            (40_002, 1_499),
            (42_499, 1_000),
            (42_500, 1_000),
            (90_000, 1_000),
        ] {
            let scenario = city_worker(year)
                .set::<us::EarnedIncomeCredit>(Money::dollars(10_000))
                .set::<Agi>(Money::dollars(agi));
            let found = scenario.eval::<city::EarnedIncomeCredit>();
            assert_eq!(found, Ok(Money::dollars(rate)), "{year} {agi}");
        }
    }
}

#[test]
fn only_city_residents_get_the_city_credit() {
    let outside = given(600, 4_000).set::<city::Resident>(false);
    assert_eq!(outside.eval::<city::EarnedIncomeCredit>(), Ok(Money::ZERO));
}

// The household credit can take the whole state credit, and the form still claims the city's.
#[test]
fn the_form_and_the_payments() {
    for (federal, needed) in [(0, false), (5, true), (600, true)] {
        let found = given(federal, 9_000).eval::<needs::It215>();
        assert_eq!(found, Ok(needed), "{federal}");
    }
    let without = given(0, 9_000).eval::<TotalPayments>().unwrap();
    let scenario = given(600, 9_000);
    let credits = scenario.eval::<EarnedIncomeCredit>().unwrap()
        + scenario.eval::<city::EarnedIncomeCredit>().unwrap();
    assert!(credits > Money::ZERO);
    assert_eq!(scenario.eval::<TotalPayments>(), Ok(without + credits));
}
