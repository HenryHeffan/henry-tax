use super::*;
use crate::engine::{Date, Fact};
use crate::facts::retirement_forms::Taxable;
use crate::facts::{self, person};
use crate::scenario::Scenario;
use crate::us::tests::{
    filer, married, with_dividends, with_interest, with_retirement, with_w2, worker,
};

fn yes<F: Fact<Value = bool>>(scenario: &Scenario) -> bool {
    scenario.eval::<F>().unwrap()
}

fn dollars_of<F: Fact<Value = Money>>(scenario: &Scenario) -> Money {
    scenario.eval::<F>().unwrap()
}

/// `worker` with other wages, which are also in box 5.
fn earning(year: u16, wages: Money) -> Scenario {
    worker(year)
        .set_on::<w2s::Wages>("w2s/w1", wages)
        .set_on::<w2s::MedicareWages>("w2s/w1", wages)
}

/// `worker` with one 1099-DIV that has REIT dividends.
fn with_reit(scenario: Scenario, amount: i64) -> Scenario {
    with_dividends(scenario, "d1")
        .set_on::<dividend_forms::Ordinary>("dividend_forms/d1", Money::dollars(amount))
        .set_on::<dividend_forms::Section199a>("dividend_forms/d1", Money::dollars(amount))
        .set::<facts::HasBrieflyHeldDividends>(false)
        .set::<facts::HasPartnershipLoss>(false)
}

#[test]
fn a_simple_return_needs_no_other_forms() {
    for year in 2023..=2025 {
        let scenario = worker(year);
        assert!(!yes::<needs::Schedule2>(&scenario));
        assert!(!yes::<needs::Schedule3>(&scenario));
        assert!(!yes::<needs::ScheduleB>(&scenario));
        assert!(!yes::<needs::Form8959>(&scenario));
        assert!(!yes::<needs::Form8960>(&scenario));
        assert!(!yes::<needs::Form6251>(&scenario));
        assert!(!yes::<needs::Form8995>(&scenario));
        assert!(!yes::<needs::Form8995a>(&scenario));
        assert!(!yes::<CapitalGainsWithoutScheduleD>(&scenario));
        assert!(!yes::<IraRollover>(&scenario));
        assert!(!yes::<PensionRollover>(&scenario));
        assert_eq!(dollars_of::<TotalWages>(&scenario), Money::dollars(60_000));
    }
    assert!(!yes::<needs::Schedule1a>(&worker(2025)));
}

#[test]
fn schedule_b() {
    for (amount, needed) in [(1_499, false), (1_500, false), (1_501, true)] {
        let amount = Money::dollars(amount);
        let interest = with_interest(filer(2025), "i1", amount, Money::ZERO);
        assert_eq!(yes::<needs::ScheduleB>(&interest), needed);
        let dividends = with_dividends(filer(2025), "d1")
            .set_on::<dividend_forms::Ordinary>("dividend_forms/d1", amount);
        assert_eq!(yes::<needs::ScheduleB>(&dividends), needed);
    }
    // Each has its own limit.
    let both = with_interest(filer(2025), "i1", Money::dollars(1_500), Money::ZERO);
    let both = with_dividends(both, "d1")
        .set_on::<dividend_forms::Ordinary>("dividend_forms/d1", Money::dollars(1_500));
    assert!(!yes::<needs::ScheduleB>(&both));
}

#[test]
fn schedule_b_lists_whole_dollars() {
    let scenario = with_interest(filer(2025), "i1", Money::cents(10_030), Money::cents(2_020));
    let listed = scenario.eval_on::<interest_form::Listed>("interest_forms/i1");
    assert_eq!(listed, Ok(Money::dollars(121)));
    let scenario = with_dividends(filer(2025), "d1")
        .set_on::<dividend_forms::Ordinary>("dividend_forms/d1", Money::cents(10_050));
    let listed = scenario.eval_on::<dividend_form::Listed>("dividend_forms/d1");
    assert_eq!(listed, Ok(Money::dollars(101)));
}

#[test]
fn form_8959() {
    for (wages, needed) in [(199_999, false), (200_000, false), (200_001, true)] {
        let scenario = earning(2025, Money::dollars(wages));
        assert_eq!(yes::<needs::Form8959>(&scenario), needed, "{wages}");
        // One job over $200,000 is enough for a couple, whose limit is higher.
        assert_eq!(yes::<needs::Form8959>(&married(scenario)), needed);
    }
    // Two jobs together only count against the couple's limit of $250,000.
    for (second, needed) in [(100_000, false), (100_001, true)] {
        let couple = married(earning(2025, Money::dollars(150_000)));
        let couple = with_w2(couple, "w2", Money::dollars(second), Money::ZERO);
        assert_eq!(yes::<needs::Form8959>(&couple), needed, "{second}");
    }
}

#[test]
fn form_8960() {
    // It is needed over the limit even when no tax is due.
    for (wages, needed) in [(199_999, false), (200_000, false), (200_001, true)] {
        let scenario = with_w2(filer(2025), "w1", Money::dollars(wages), Money::ZERO);
        assert_eq!(yes::<needs::Form8960>(&scenario), needed, "{wages}");
    }
}

#[test]
fn form_6251_can_be_needed_without_any_tax() {
    let about = "dividend_forms/d1";
    let wealthy = |foreign: Money| {
        with_dividends(earning(2025, Money::dollars(447_000)), "d1")
            .set_on::<dividend_forms::Ordinary>(about, Money::dollars(700_000))
            .set_on::<dividend_forms::Qualified>(about, Money::dollars(700_000))
            .set_on::<dividend_forms::ForeignTax>(about, foreign)
            .set::<facts::HasBrieflyHeldDividends>(false)
            .set::<facts::ForeignTaxMayNotCount>(false)
    };
    let none = wealthy(Money::ZERO);
    let gap = dollars_of::<IncomeTax>(&none) - dollars_of::<MinimumTaxBeforeRegularTax>(&none);
    assert!(gap > Money::ZERO && gap < Money::dollars(299), "{gap:?}");
    assert!(!yes::<needs::Form6251>(&none));
    assert!(!yes::<needs::Schedule3>(&none));
    // The credit for foreign tax is taken off line 10, but not line 7.
    for (foreign, needed) in [(gap, false), (gap + Money::dollars(1), true)] {
        let scenario = wealthy(foreign);
        assert_eq!(yes::<needs::Form6251>(&scenario), needed);
        assert!(yes::<needs::Schedule3>(&scenario));
        assert_eq!(dollars_of::<AlternativeMinimumTax>(&scenario), Money::ZERO);
    }
}

#[test]
fn which_form_for_reit_dividends() {
    // Income before this deduction is wages, $120 of interest and $1,000, less $15,750.
    for (wages, short, long) in [
        (211_929, true, false),
        (211_930, true, false),
        (211_931, false, true),
    ] {
        let scenario = with_reit(earning(2025, Money::dollars(wages)), 1_000);
        assert_eq!(yes::<needs::Form8995>(&scenario), short, "{wages}");
        assert_eq!(yes::<needs::Form8995a>(&scenario), long, "{wages}");
        assert_eq!(
            dollars_of::<BusinessDeduction>(&scenario),
            Money::dollars(200)
        );
    }
}

#[test]
fn schedule_1a_is_for_people_who_are_65() {
    let born = crate::engine::Date::new(1950, 1, 1).unwrap();
    let older = worker(2025).set_on::<person::BirthDate>("person/p1", born);
    assert!(yes::<needs::Schedule1a>(&older));
}

#[test]
fn early_withdrawals_go_on_schedule_2() {
    let early = with_retirement(worker(2025), "r1", Money::dollars(1_000))
        .set_on::<Code>("retirement_forms/r1", RetirementCode::Early1)
        .set::<facts::MayAvoidEarlyWithdrawalTax>(false);
    assert!(yes::<needs::Schedule2>(&early));
}

#[test]
fn payments_are_shown_only_if_some_are_not_taxed() {
    let about = "retirement_forms/r1";
    let all = with_retirement(worker(2025), "r1", Money::dollars(1_000));
    assert_eq!(dollars_of::<PensionPaymentsShown>(&all), Money::ZERO);
    let some = all.set_on::<Taxable>(about, Money::dollars(900));
    assert_eq!(
        dollars_of::<PensionPaymentsShown>(&some),
        Money::dollars(1_000)
    );
    assert_eq!(dollars_of::<IraPaymentsShown>(&some), Money::ZERO);
    assert!(!yes::<PensionRollover>(&some));

    let rolled = with_retirement(worker(2025), "r1", Money::dollars(1_000))
        .set_on::<Taxable>(about, Money::ZERO)
        .set_on::<Code>(about, RetirementCode::DirectRolloverG);
    assert_eq!(
        dollars_of::<PensionPaymentsShown>(&rolled),
        Money::dollars(1_000)
    );
    assert!(yes::<PensionRollover>(&rolled));
    assert!(!yes::<IraRollover>(&rolled));
}

#[test]
fn a_roth_ira_is_an_ira_whatever_its_box_says() {
    for marked in [false, true] {
        let roth = with_retirement(worker(2025), "r1", Money::dollars(1_000))
            .set_on::<Taxable>("retirement_forms/r1", Money::ZERO)
            .set_on::<Ira>("retirement_forms/r1", marked)
            .set_on::<Code>("retirement_forms/r1", RetirementCode::RothQ);
        assert_eq!(dollars_of::<IraPaymentsShown>(&roth), Money::dollars(1_000));
        assert_eq!(dollars_of::<PensionPaymentsShown>(&roth), Money::ZERO);
    }
}

#[test]
fn schedule_eic_shows_how_long_a_child_was_there() {
    let on = "dependent/d1";
    for year in 2023..=2025 {
        let born = |year| Date::new(year, 1, 1).unwrap();
        let child = worker(year)
            .add(on)
            .set_on::<child::BirthDate>(on, born(year - 1))
            .set_on::<child::LivedWithYouAllYear>(on, true);
        assert_eq!(child.eval_on::<dependent::MonthsAtHome>(on), Ok(12));
        let away = child.set_on::<child::LivedWithYouAllYear>(on, false);
        assert!(away.eval_on::<dependent::MonthsAtHome>(on).is_err());
        // More than half of the year, but less than 7 months, is 7.
        for (months, shown) in [(6, 7), (7, 7), (8, 8), (11, 11), (13, 12)] {
            let answered = away.clone().set_on::<child::MonthsLivedWithYou>(on, months);
            assert_eq!(answered.eval_on::<dependent::MonthsAtHome>(on), Ok(shown));
        }
        // A baby who was there for most of their life has 12, and nobody asks.
        let baby = away.set_on::<child::BirthDate>(on, born(year));
        assert_eq!(baby.eval_on::<dependent::MonthsAtHome>(on), Ok(12));
    }
}
