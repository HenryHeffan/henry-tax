use super::*;
use crate::engine::Parameter;

/// Each row of the printed state tax table, which was the same for 2023, 2024 and 2025: at least,
/// but less than, and the tax for a single filer, married filing jointly, and head of household.
fn printed() -> Vec<[i64; 5]> {
    serde_json::from_str(include_str!("../tax_table/state.json")).unwrap()
}

fn tax(year: u16, status: FilingStatus, taxable: i64) -> Money {
    let rates = TaxRates::for_year(year).unwrap();
    let table = TaxTableRates::for_year(year).unwrap();
    let limit = TaxTableLimit::for_year(year).unwrap();
    tax_on(Money::dollars(taxable), table(status), rates(status), limit)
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

// The schedule for single filers: $600 plus 5.5% over $13,900, then $4,271 plus 6% over $80,650.
#[test]
fn the_rate_schedule() {
    for year in 2023..=2025 {
        for (taxable, cents) in [
            (65_000, 60_000 + (65_000 - 13_900) * 11 / 2),
            (80_650, 60_000 + (80_650 - 13_900) * 11 / 2),
            (80_651, 427_100 + 6),
            (99_650, 427_100 + (99_650 - 80_650) * 6),
        ] {
            let expected = Money::cents(cents).round(RoundTo::Dollar, Rounding::HalfUp);
            assert_eq!(
                tax(year, FilingStatus::Single, taxable),
                expected,
                "{taxable}"
            );
        }
    }
}
