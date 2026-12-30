use super::*;
use crate::engine::{EntityId, Fact};
use crate::scenario::Scenario;
use crate::us::tests::{filer, married, with_benefits, with_w2};
use crate::us::{Refund, TotalIncome, WithheldOn1099s};

fn dollars_of<F: Fact<Value = Money>>(scenario: &Scenario) -> Money {
    scenario.eval::<F>().unwrap()
}

/// Someone with wages and benefits, and nothing unusual about either.
fn retired(year: u16, wages: i64, benefits: i64) -> Scenario {
    let scenario = with_w2(filer(year), "w1", Money::dollars(wages), Money::ZERO);
    with_benefits(scenario, "s1", Money::dollars(benefits)).set::<facts::HasUnusualBenefits>(false)
}

#[test]
fn how_much_is_taxed() {
    for year in 2023..=2025 {
        // Half of 20,000 counts, so the limits are 15,000 and 24,000 of wages.
        for (wages, taxed) in [
            (14_999, 0),
            (15_000, 0),
            (15_001, 1),
            (15_002, 1),
            (16_000, 500),
            (24_000, 4_500),
            (24_001, 4_501),
            (30_000, 9_600),
            // 85% of the benefits is the most.
            (38_706, 17_000),
            (38_705, 16_999),
            (500_000, 17_000),
        ] {
            let scenario = retired(year, wages, 20_000);
            assert_eq!(
                dollars_of::<TaxableBenefits>(&scenario),
                Money::dollars(taxed),
                "{wages}"
            );
            assert_eq!(
                dollars_of::<TotalIncome>(&scenario),
                Money::dollars(wages + taxed)
            );
        }
    }
}

#[test]
fn couples_have_higher_limits() {
    // Half of 20,000 counts, so the limits are 22,000 and 34,000 of wages.
    for (wages, taxed) in [(22_000, 0), (22_002, 1), (34_000, 6_000), (35_000, 6_850)] {
        let scenario = married(retired(2025, wages, 20_000));
        assert_eq!(
            dollars_of::<TaxableBenefits>(&scenario),
            Money::dollars(taxed),
            "{wages}"
        );
    }
}

#[test]
fn small_benefits_have_their_own_limit() {
    // Half of the benefits is less than half of the income over the limit.
    let scenario = retired(2025, 33_000, 2_000);
    // 1,000, and 85% of nothing.
    assert_eq!(
        dollars_of::<TaxableBenefits>(&scenario),
        Money::dollars(1_000)
    );
}

#[test]
fn both_forms_count_together() {
    let couple = married(retired(2025, 30_000, 12_000));
    let couple = with_benefits(couple, "s2", Money::dollars(8_000))
        .set_on::<benefit_forms::FederalWithheld>("benefit_forms/s2", Money::dollars(560));
    assert_eq!(dollars_of::<Benefits>(&couple), Money::dollars(20_000));
    assert_eq!(
        dollars_of::<TaxableBenefits>(&couple),
        Money::dollars(4_000)
    );
    assert_eq!(dollars_of::<WithheldOn1099s>(&couple), Money::dollars(560));
}

#[test]
fn the_question_only_comes_up_when_benefits_are_taxed() {
    let wages = |amount| {
        let scenario = with_w2(filer(2025), "w1", Money::dollars(amount), Money::ZERO);
        // Without an answer to it.
        with_benefits(scenario, "s1", Money::dollars(20_000))
    };
    assert!(wages(15_000).eval::<TaxableBenefits>().is_ok());
    let asked = wages(15_001);
    assert_eq!(
        asked.blocked::<TaxableBenefits>(),
        ["facts.has_unusual_benefits of return/r1"]
    );
    let unusual = asked.set::<facts::HasUnusualBenefits>(true);
    assert_eq!(unusual.eval::<found::UnusualBenefits>(), Ok(true));
    assert!(unusual.eval::<Refund>().is_err());
    // Nobody without benefits is asked.
    let none = with_w2(filer(2025), "w1", Money::dollars(90_000), Money::ZERO);
    assert_eq!(none.eval::<TaxableBenefits>(), Ok(Money::ZERO));
}

#[test]
fn repaying_more_than_was_paid_stops_the_return() {
    for (cents, stops) in [(-100, true), (0, false), (100, false)] {
        let scenario = with_w2(filer(2025), "w1", Money::dollars(9_000), Money::ZERO);
        let scenario = with_benefits(scenario, "s1", Money::cents(cents));
        assert_eq!(scenario.eval::<found::UnusualBenefits>(), Ok(stops));
    }
}

#[test]
fn a_missing_box_is_asked_for() {
    let scenario = retired(2025, 30_000, 20_000)
        .add("benefit_forms/s2")
        .set_on::<benefit_forms::Owner>("benefit_forms/s2", EntityId::new("p1").unwrap());
    let blocked = scenario.blocked::<TaxableBenefits>();
    assert_eq!(
        blocked,
        ["facts.benefit_forms.benefits of benefit_forms/s2"]
    );
}

#[test]
fn one_negative_form_lowers_the_other() {
    let couple = married(retired(2025, 30_000, 20_500));
    let couple = with_benefits(couple, "s2", Money::dollars(-500));
    assert_eq!(dollars_of::<Benefits>(&couple), Money::dollars(20_000));
    assert_eq!(couple.eval::<found::UnusualBenefits>(), Ok(false));
    assert_eq!(
        dollars_of::<TaxableBenefits>(&couple),
        Money::dollars(4_000)
    );
}
