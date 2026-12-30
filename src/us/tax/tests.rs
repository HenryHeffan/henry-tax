use super::*;
use crate::engine::Parameter;

/// Each row of the printed tax table: at least, but less than, and the tax for a single filer,
/// married filing jointly, married filing separately, and head of household.
fn printed(year: u16) -> Vec<[i64; 6]> {
    let text = match year {
        2023 => include_str!("../tax_table/2023.json"),
        2024 => include_str!("../tax_table/2024.json"),
        _ => include_str!("../tax_table/2025.json"),
    };
    serde_json::from_str(text).unwrap()
}

fn tax(year: u16, status: FilingStatus, taxable: Money) -> Money {
    let rates = TaxRates::for_year(year).unwrap();
    let limit = TaxTableLimit::for_year(year).unwrap();
    tax_on(taxable, rates(status), limit)
}

#[test]
fn every_row_of_the_printed_table() {
    use FilingStatus::{HeadOfHousehold, MarriedJoint, MarriedSeparate, Single, SurvivingSpouse};
    for year in 2023..=2025 {
        let rows = printed(year);
        assert_eq!(rows.len(), 2_062);
        let mut next = 0;
        for [from, to, single, joint, separate, head] in rows {
            assert_eq!(from, next, "{year}");
            next = to;
            // The first and last whole dollar in the row.
            for taxable in [from, to - 1].map(Money::dollars) {
                for (status, expected) in [
                    (Single, single),
                    (MarriedJoint, joint),
                    (SurvivingSpouse, joint),
                    (MarriedSeparate, separate),
                    (HeadOfHousehold, head),
                ] {
                    let found = tax(year, status, taxable);
                    assert_eq!(
                        found,
                        Money::dollars(expected),
                        "{year} {status:?} {taxable}"
                    );
                }
            }
        }
        assert_eq!(next, 100_000);
    }
}

// From $100,000 the instructions multiply by a rate and subtract an amount. These are the rates
// and amounts printed for single filers.
#[test]
fn the_computation_worksheet() {
    for (year, taxable, percent, subtract) in [
        (2023, 100_000, 24, 660_000),
        (2023, 182_100, 24, 660_000),
        (2023, 182_101, 32, 2_116_800),
        (2023, 578_126, 37, 3_966_800),
        (2024, 100_000, 22, 494_700),
        (2024, 100_526, 24, 695_750),
        (2024, 243_726, 35, 2_962_525),
        (2025, 100_000, 22, 508_600),
        (2025, 103_350, 22, 508_600),
        (2025, 103_351, 24, 715_300),
        (2025, 250_526, 35, 3_045_275),
        (2025, 626_351, 37, 4_297_975),
    ] {
        let expected = Money::cents(taxable * percent - subtract);
        assert_eq!(
            tax(year, FilingStatus::Single, Money::dollars(taxable)),
            expected.round(RoundTo::Dollar, Rounding::HalfUp),
            "{year} {taxable}"
        );
    }
}
