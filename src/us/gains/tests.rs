//! Tests of sales. Every amount is invented.

use crate::engine::{EntityId, Money};
use crate::facts::{self, FilingStatus, broker_forms, dividend_forms};
use crate::scenario::Scenario;
use crate::us::tests::{filer, with_dividends, with_w2};
use crate::us::{self, CapitalGain, LowerRateIncome, Refund};

const YEARS: std::ops::RangeInclusive<u16> = 2023..=2025;

/// Adds a broker with the proceeds and cost of short-term sales, and then of long-term ones.
fn with_sales(scenario: Scenario, name: &str, amounts: [i64; 4]) -> Scenario {
    let about = &format!("broker_forms/{name}");
    let [short_proceeds, short_cost, long_proceeds, long_cost] = amounts.map(Money::cents);
    scenario
        .add(about)
        .set_on::<broker_forms::Owner>(about, EntityId::new("p1").unwrap())
        .set_on::<broker_forms::NeedsForm8949>(about, false)
        .set_on::<broker_forms::HasSpecialSales>(about, false)
        .set_on::<broker_forms::ShortProceeds>(about, short_proceeds)
        .set_on::<broker_forms::ShortCost>(about, short_cost)
        .set_on::<broker_forms::LongProceeds>(about, long_proceeds)
        .set_on::<broker_forms::LongCost>(about, long_cost)
        .set_on::<broker_forms::FederalWithheld>(about, Money::ZERO)
        .set_on::<broker_forms::StateWithheld>(about, Money::ZERO)
        .set::<facts::HadOpportunityFund>(false)
}

fn with_old_loss(scenario: Scenario, loss: i64) -> Scenario {
    scenario
        .set::<facts::HasCapitalLossCarryover>(true)
        .set::<facts::HadOpportunityFund>(false)
        .set::<facts::ShortLossCarryover>(Money::dollars(loss))
        .set::<facts::LongLossCarryover>(Money::ZERO)
}

fn worker(year: u16) -> Scenario {
    with_w2(filer(year), "w1", Money::dollars(60_000), Money::ZERO)
}

#[test]
fn a_loss_is_limited() {
    for year in YEARS {
        for (loss, counted) in [
            (2_999, 2_999),
            (3_000, 3_000),
            (3_001, 3_000),
            (9_000, 3_000),
        ] {
            let sold = with_sales(worker(year), "b1", [0, loss * 100, 0, 0]);
            assert_eq!(
                sold.eval::<CapitalGain>(),
                Ok(Money::ZERO - Money::dollars(counted))
            );
            assert_eq!(sold.eval::<LowerRateIncome>(), Ok(Money::ZERO));
            assert_eq!(
                sold.eval::<us::Agi>(),
                Ok(Money::dollars(60_000 - counted)),
                "{year}"
            );
        }
    }
}

#[test]
fn only_the_long_term_part_of_a_gain_gets_lower_rates() {
    // Each is a short-term and a long-term gain, and how much of both gets the lower rates.
    for (short, long, lower) in [
        (500, 0, 0),
        (500, 700, 700),
        (-500, 700, 200),
        (-700, 700, 0),
        (-701, 700, 0),
        (700, -500, 0),
        (0, 1, 1),
    ] {
        let amounts = [
            (10_000 + short) * 100,
            1_000_000,
            (10_000 + long) * 100,
            1_000_000,
        ];
        let sold = with_sales(worker(2025), "b1", amounts);
        assert_eq!(
            sold.eval::<LowerRateIncome>(),
            Ok(Money::dollars(lower)),
            "{short} {long}"
        );
    }
}

#[test]
fn cents_are_added_before_rounding() {
    let sold = with_sales(worker(2024), "b1", [10_049, 0, 0, 0]);
    let sold = with_sales(sold, "b2", [10_049, 0, 0, 0]);
    assert_eq!(
        sold.eval::<us::ShortTermProceeds>(),
        Ok(Money::dollars(201))
    );
}

#[test]
fn schedule_d_is_only_for_sales_and_old_losses() {
    let funds = with_dividends(worker(2025), "d1")
        .set_on::<dividend_forms::Payer>("dividend_forms/d1", "A Fund".into())
        .set_on::<dividend_forms::CapitalGain>("dividend_forms/d1", Money::dollars(100));
    assert_eq!(funds.eval::<us::needs::ScheduleD>(), Ok(false));
    assert_eq!(funds.eval::<us::CapitalGainsWithoutScheduleD>(), Ok(true));
    // Nobody without Schedule D is asked about opportunity funds.
    assert_eq!(funds.eval::<CapitalGain>(), Ok(Money::dollars(100)));
    let carried = funds
        .set::<facts::HasCapitalLossCarryover>(true)
        .set::<facts::HadOpportunityFund>(false)
        .set::<facts::ShortLossCarryover>(Money::dollars(30))
        .set::<facts::LongLossCarryover>(Money::ZERO);
    assert_eq!(carried.eval::<us::needs::ScheduleD>(), Ok(true));
    assert_eq!(
        carried.eval::<us::CapitalGainsWithoutScheduleD>(),
        Ok(false)
    );
    assert_eq!(carried.eval::<CapitalGain>(), Ok(Money::dollars(70)));
}

#[test]
fn a_loss_does_not_lower_the_investment_income_for_the_credit() {
    let sold = with_sales(worker(2025), "b1", [0, 200_000, 0, 0]);
    assert_eq!(
        sold.eval::<us::InvestmentIncomeForCredit>(),
        Ok(Money::ZERO)
    );
    assert_eq!(
        sold.eval::<us::InvestmentIncome>(),
        Ok(Money::ZERO - Money::dollars(2_000))
    );
}

#[test]
fn what_needs_more_than_totals_stops() {
    let gap = ["unsupported us.unhandled.unusual_sales of return/r1"];
    let b1 = "broker_forms/b1";
    for year in YEARS {
        let sold = with_sales(worker(year), "b1", [500, 400, 0, 0]);
        assert!(sold.eval::<Refund>().is_ok());
        for stopped in [
            sold.clone().set_on::<broker_forms::NeedsForm8949>(b1, true),
            sold.clone()
                .set_on::<broker_forms::HasSpecialSales>(b1, true),
            with_old_loss(sold.clone(), -100),
            sold.clone()
                .set_on::<broker_forms::StateWithheld>(b1, Money::cents(1)),
            sold.clone().set::<facts::HadOpportunityFund>(true),
        ] {
            assert_eq!(stopped.blocked::<Refund>(), gap, "{year}");
        }
    }
}

#[test]
fn a_separate_return_has_half_the_limit() {
    // Separate returns stop for now, but the limit is already right.
    let sold = with_sales(worker(2024), "b1", [0, 200_000, 0, 0])
        .set::<FilingStatus>(FilingStatus::MarriedSeparate);
    assert_eq!(
        sold.eval::<CapitalGain>(),
        Ok(Money::ZERO - Money::dollars(1_500))
    );
}

#[test]
fn a_loss_can_leave_less_than_no_income() {
    for year in YEARS {
        let little = with_w2(filer(year), "w1", Money::dollars(400), Money::dollars(40));
        let lost = with_old_loss(little, 5_000);
        assert_eq!(
            lost.eval::<us::Agi>(),
            Ok(Money::ZERO - Money::dollars(2_600))
        );
        assert_eq!(lost.eval::<us::TaxableIncome>(), Ok(Money::ZERO));
        assert_eq!(lost.eval::<us::MedicalFloor>(), Ok(Money::ZERO));
        assert_eq!(lost.eval::<us::TotalTax>(), Ok(Money::ZERO), "{year}");
    }
}
