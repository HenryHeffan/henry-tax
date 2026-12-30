use super::*;
use crate::engine::Parameter;

/// Each row of the printed city tax table, which was the same for 2023, 2024 and 2025: at least,
/// but less than, and the tax for a single filer, married filing jointly, and head of household.
fn printed() -> Vec<[i64; 5]> {
    serde_json::from_str(include_str!("../tax_table/city.json")).unwrap()
}

fn tax(year: u16, status: FilingStatus, taxable: i64) -> Money {
    let rates = CityTaxRates::for_year(year).unwrap();
    let limit = TaxTableLimit::for_year(year).unwrap();
    tax_on(Money::dollars(taxable), rates(status), limit)
}

#[test]
fn every_row_of_the_printed_table() {
    use FilingStatus::{HeadOfHousehold, MarriedJoint, MarriedSeparate, Single, SurvivingSpouse};
    let rows = printed();
    assert_eq!(rows.len(), 1_302);
    for year in 2023..=2025 {
        let mut next = 0;
        for [from, to, single, joint, head] in &rows {
            assert_eq!(*from, next);
            next = *to;
            for taxable in [*from, to - 1] {
                for (status, expected) in [
                    (Single, single),
                    (MarriedSeparate, single),
                    (MarriedJoint, joint),
                    (SurvivingSpouse, joint),
                    (HeadOfHousehold, head),
                ] {
                    let found = tax(year, status, taxable);
                    assert_eq!(
                        found,
                        Money::dollars(*expected),
                        "{year} {status:?} {taxable}"
                    );
                }
            }
        }
        assert_eq!(next, 65_000);
    }
}

// The schedule for single filers over $50,000: $1,813 plus 3.876% of the excess.
#[test]
fn the_rate_schedule() {
    for year in 2023..=2025 {
        // 1,813 + 581.40 = 2,394.40, and 1,813 + 1,938 = 3,751.
        assert_eq!(
            tax(year, FilingStatus::Single, 65_000),
            Money::dollars(2_394)
        );
        assert_eq!(
            tax(year, FilingStatus::Single, 100_000),
            Money::dollars(3_751)
        );
    }
}
