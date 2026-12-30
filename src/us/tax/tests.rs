use super::*;
use crate::engine::Parameter;
use crate::us::tests::{filer, married};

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

// The Qualified Dividends and Capital Gain Tax Worksheet, for a single filer in 2025. No tax up to
// 48,350, 15% up to 533,400 and then 20%.
#[test]
fn dividends_and_gains_have_lower_rates() {
    let tax = |taxable: i64, lower: i64| {
        filer(2025)
            .set::<TaxableIncome>(Money::dollars(taxable))
            .set::<LowerRateIncome>(Money::dollars(lower))
            .eval::<IncomeTax>()
            .unwrap()
    };
    let table = |taxable: i64| tax_of(2025, taxable);
    // All below the first limit, even when it is more than taxable income.
    assert_eq!(tax(48_350, 48_350), Money::ZERO);
    assert_eq!(tax(10_000, 48_350), Money::ZERO);
    assert_eq!(tax(48_350, 8_350), table(40_000));
    // The part over it: 15% of 1,650.
    assert_eq!(
        tax(50_000, 10_000),
        table(40_000) + Money::cents(24_750).round(RoundTo::Dollar, Rounding::HalfUp)
    );
    // All between the two.
    assert_eq!(tax(100_000, 10_000), table(90_000) + Money::dollars(1_500));
    // 15% of 33,400 and 20% of 66,600.
    assert_eq!(
        tax(600_000, 100_000),
        table(500_000) + Money::dollars(5_010 + 13_320)
    );
    // All over the second limit.
    assert_eq!(
        tax(700_000, 100_000),
        table(600_000) + Money::dollars(20_000)
    );
    // Nothing at the lower rates.
    assert_eq!(tax(60_000, 0), table(60_000));
    // Rounding in the table can make the ordinary tax lower.
    assert!(tax(48_400, 100) <= table(48_400));
}

fn tax_of(year: u16, taxable: i64) -> Money {
    tax(year, FilingStatus::Single, Money::dollars(taxable))
}

#[test]
fn limits_of_the_lower_rates() {
    use FilingStatus::{MarriedJoint, Single};
    for (year, zero, joint_zero, middle, joint_middle) in [
        (2023, 44_625, 89_250, 492_300, 553_850),
        (2024, 47_025, 94_050, 518_900, 583_750),
        (2025, 48_350, 96_700, 533_400, 600_050),
    ] {
        for (status, zero, middle) in [
            (Single, zero, middle),
            (MarriedJoint, joint_zero, joint_middle),
        ] {
            let scenario = if status == Single {
                filer(year)
            } else {
                married(filer(year))
            };
            // Nothing but dividends, so each limit shows by itself.
            let tax = |taxable: i64| {
                scenario
                    .clone()
                    .set::<TaxableIncome>(Money::dollars(taxable))
                    .set::<LowerRateIncome>(Money::dollars(taxable))
                    .eval::<IncomeTax>()
                    .unwrap()
            };
            assert_eq!(tax(zero), Money::ZERO);
            assert_eq!(tax(zero + 100), Money::dollars(15));
            let round = |cents| Money::cents(cents).round(RoundTo::Dollar, Rounding::HalfUp);
            assert_eq!(tax(middle), round((middle - zero) * 15));
            assert_eq!(
                tax(middle + 100),
                round((middle - zero) * 15) + Money::dollars(20)
            );
        }
    }
}
