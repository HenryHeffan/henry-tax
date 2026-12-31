//! Every amount here is invented.

use super::*;
use crate::ny::unhandled;
use crate::scenario::Scenario;

const QUESTION: [&str; 1] = ["facts.new_york.has_build_america_interest of return/r1"];

fn with(year: u16, agi: i64, interest: i64) -> Scenario {
    Scenario::new(year)
        .set::<us::Agi>(Money::dollars(agi))
        .set::<us::TaxableInterest>(Money::dollars(interest))
}

#[test]
fn the_household_credit_only_asks_when_a_row_changes() {
    for year in [2023, 2024, 2025] {
        for (agi, interest, city, asked) in [
            (28_000, 1, false, false),
            (28_001, 1, false, true),
            (28_500, 499, false, false),
            (28_500, 500, false, true),
            (28_500, 0, false, false),
            (60_000, 31_999, false, false),
            (60_000, 32_000, false, true),
            // Only the city's table has a row that ends at 12,500.
            (12_600, 100, false, false),
            (12_600, 99, true, false),
            (12_600, 100, true, true),
        ] {
            let single = with(year, agi, interest)
                .set::<FilingStatus>(FilingStatus::Single)
                .set::<FamilySize>(1)
                .set::<Resident>(city);
            let blocked = single.blocked::<found::BondsInHouseholdCredit>();
            let expected = if asked { &QUESTION[..] } else { &[] };
            assert_eq!(blocked, expected, "{agi} with {interest} in {year}");
        }
    }
    // For a family, each person adds something until 32,000.
    let family = with(2025, 32_001, 1)
        .set::<FilingStatus>(FilingStatus::HeadOfHousehold)
        .set::<FamilySize>(3)
        .set::<Resident>(false);
    assert_eq!(family.blocked::<found::BondsInHouseholdCredit>(), QUESTION);
    let yes = family.set::<HasBuildAmericaInterest>(true);
    assert_eq!(
        yes.blocked::<unhandled::BondsInHouseholdCredit>(),
        ["unsupported ny.unhandled.bonds_in_household_credit of return/r1"]
    );
}

#[test]
fn the_child_credit_only_asks_over_the_limit() {
    for year in [2023, 2024] {
        for (children, interest, over, asked) in [
            (1, 1, 1_000, true),
            (0, 1, 1_000, false),
            (1, 0, 1_000, false),
            (1, 1, 0, false),
        ] {
            let family = with(year, 111_000, interest)
                .set::<Children>(children)
                .set::<IncomeOverLimit>(Money::dollars(over));
            let expected = if asked { &QUESTION[..] } else { &[] };
            assert_eq!(family.blocked::<found::BondsInChildCredit>(), expected);
        }
    }
}
