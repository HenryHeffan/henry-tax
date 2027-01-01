//! Every person and amount here is invented.

use super::*;
use crate::engine::EntityId;
use crate::facts::Relationship;
use crate::facts::{self, dependents};
use crate::scenario::Scenario;
use crate::us::tests::{filer, married, with_w2};
use crate::us::{ChildCredits, Refund, Schedule3Credits, TaxAfterCredits};

const YEARS: [u16; 3] = [2023, 2024, 2025];

/// Someone's child, who lived with them all year, and what looking after them cost.
fn with_child(scenario: Scenario, name: &str, born: Date, cents: i64) -> Scenario {
    let about = &format!("dependent/{name}");
    scenario
        .add(about)
        .set_on::<Relationship>(about, Relationship::Son)
        .set_on::<child::BirthDate>(about, born)
        .set_on::<child::LivedWithYouAllYear>(about, true)
        .set_on::<child::Special>(about, false)
        .set_on::<child::SsnValidForWork>(about, true)
        .set_on::<child::CareCosts>(about, Money::cents(cents))
}

fn paid(scenario: Scenario, employee: bool) -> Scenario {
    let about = "care_providers/c1";
    scenario
        .set::<HasDependents>(true)
        .set::<dependents::Complete>(true)
        .set::<facts::HadLateNumber>(false)
        .set::<facts::LostChildCredits>(false)
        .set::<facts::HasUnlistedChild>(false)
        .set::<facts::PaidOverHalfOfHome>(false)
        .set::<PaidForCare>(true)
        .set::<HasUnusualCare>(false)
        .set::<care_providers::Complete>(true)
        .add(about)
        .set_on::<care_providers::Owner>(about, EntityId::new("p1").unwrap())
        .set_on::<care_providers::Amount>(about, Money::dollars(9_000))
        .set_on::<care_providers::Employee>(about, employee)
}

/// A couple who each have a job.
fn couple(year: u16, first: i64, second: i64) -> Scenario {
    let one = with_w2(
        married(filer(year)),
        "w1",
        Money::dollars(first),
        Money::ZERO,
    );
    let two = with_w2(one, "w2", Money::dollars(second), Money::ZERO)
        .set_on::<w2s::Owner>("w2s/w2", EntityId::new("p2").unwrap());
    paid(two, false)
}

fn young(year: u16) -> Date {
    Date::new(year - 4, 6, 1).unwrap()
}

#[test]
fn care_for_a_grandchild_or_sibling_counts_like_care_for_a_child() {
    for year in YEARS {
        let own = with_child(couple(year, 60_000, 60_000), "d1", young(year), 250_000);
        assert!(own.eval::<CareCredit>().unwrap() > Money::ZERO);
        for kind in [
            Relationship::Grandchild,
            Relationship::Niece,
            Relationship::Nephew,
            Relationship::Brother,
            Relationship::Sister,
        ] {
            let other = own
                .clone()
                .set_on::<Relationship>("dependent/d1", kind)
                .set_on::<child::RelativeWithMoreIncome>("dependent/d1", false);
            assert_eq!(other.eval::<CareCredit>(), own.eval::<CareCredit>());
        }
    }
}

#[test]
fn one_child_and_two_have_different_limits() {
    for year in YEARS {
        for (cents, counted) in [(299_949, 2_999), (300_000, 3_000), (300_100, 3_000)] {
            let one = with_child(couple(year, 60_000, 60_000), "d1", young(year), cents);
            assert_eq!(one.eval::<LimitedCareCosts>(), Ok(Money::dollars(counted)));
        }
        // The other child raises the limit without costing anything.
        for (cost, counted) in [(5_999, 5_999), (6_000, 6_000), (6_001, 6_000)] {
            let one = with_child(couple(year, 60_000, 60_000), "d1", young(year), cost * 100);
            let two = with_child(one, "d2", young(year), 0);
            assert_eq!(two.eval::<LimitedCareCosts>(), Ok(Money::dollars(counted)));
            assert_eq!(
                two.eval::<CareCredit>(),
                Ok((Money::dollars(counted) * Rate::billionths(200_000_000))
                    .round(DOLLAR, Rounding::HalfUp))
            );
        }
    }
}

#[test]
fn care_counts_until_the_13th_birthday() {
    for year in YEARS {
        for (month, day, counts) in [(1, 1, false), (1, 2, true), (12, 31, true)] {
            let born = Date::new(year - 13, month, day).unwrap();
            let family = with_child(couple(year, 60_000, 60_000), "d1", born, 100_000);
            assert_eq!(
                family.eval_on::<dependent::CanBeInCare>("dependent/d1"),
                Ok(counts)
            );
            let costs = if counts { 1_000 } else { 0 };
            assert_eq!(family.eval::<CareCosts>(), Ok(Money::dollars(costs)));
            assert_eq!(family.blocked::<Refund>(), Vec::<String>::new());
        }
    }
}

#[test]
fn the_lower_earner_limits_the_costs() {
    for (second, counted) in [(0, 0), (2_999, 2_999), (3_000, 3_000), (3_001, 3_000)] {
        let family = with_child(couple(2025, 80_000, second), "d1", young(2025), 500_000);
        assert_eq!(
            family.eval::<CareCostsThatCount>(),
            Ok(Money::dollars(counted))
        );
        assert_eq!(
            family.eval_on::<person::OtherEarnedIncomeForCare>("person/p1"),
            Ok(Money::dollars(second))
        );
    }
    // Someone alone has only their own pay, which goes on both lines.
    let alone = with_w2(filer(2025), "w1", Money::dollars(50_000), Money::ZERO)
        .set::<FilingStatus>(FilingStatus::Single);
    let alone = with_child(paid(alone, false), "d1", young(2025), 500_000);
    assert_eq!(
        alone.eval_on::<person::OtherEarnedIncomeForCare>("person/p1"),
        Ok(Money::dollars(50_000))
    );
    assert_eq!(
        alone.eval::<CareCostsThatCount>(),
        Ok(Money::dollars(3_000))
    );
}

#[test]
fn the_share_falls_with_income() {
    for year in YEARS {
        for (agi, percent) in [
            (0, 35),
            (15_000, 35),
            (15_001, 34),
            (17_000, 34),
            (17_001, 33),
            (41_000, 22),
            (41_001, 21),
            (43_000, 21),
            (43_001, 20),
            (500_000, 20),
        ] {
            let scenario = Scenario::new(year).set::<Agi>(Money::dollars(agi));
            assert_eq!(scenario.eval::<CareCreditPercent>(), Ok(percent), "{agi}");
        }
        let cent_over = Scenario::new(year).set::<Agi>(Money::cents(1_500_001));
        assert_eq!(cent_over.eval::<CareCreditPercent>(), Ok(34));
    }
}

#[test]
fn it_only_lowers_tax_and_comes_before_the_child_tax_credit() {
    let family = with_child(couple(2025, 80_000, 40_000), "d1", young(2025), 500_000);
    assert_eq!(family.eval::<CareCredit>(), Ok(Money::dollars(600)));
    assert_eq!(family.eval::<ChildCredits>(), Ok(Money::dollars(2_200)));
    let before = family.eval::<TaxBeforeCredits>().unwrap();
    assert_eq!(
        family.eval::<TaxAfterCredits>(),
        Ok(before - Money::dollars(2_800))
    );
    // With this little tax, all of it goes to this credit, and none is left for the other.
    let family = with_child(couple(2025, 24_000, 10_000), "d1", young(2025), 500_000);
    let tax = family.eval::<TaxBeforeCredits>().unwrap();
    assert!(tax > Money::ZERO && tax < Money::dollars(750));
    assert_eq!(family.eval::<CareCredit>(), Ok(tax));
    assert_eq!(family.eval::<Schedule3Credits>(), Ok(tax));
    assert_eq!(family.eval::<ChildCredits>(), Ok(Money::ZERO));
}

#[test]
fn what_stops_it() {
    for year in YEARS {
        let family = || with_child(couple(year, 60_000, 60_000), "d1", young(year), 100_000);
        assert_eq!(family().blocked::<Refund>(), Vec::<String>::new());
        let gap = ["unsupported us.unhandled.unusual_care of return/r1"];
        assert_eq!(
            family().set::<HasUnusualCare>(true).blocked::<Refund>(),
            gap
        );
        let nanny = family().set_on::<care_providers::Employee>("care_providers/c1", true);
        assert_eq!(nanny.blocked::<Refund>(), gap);
        assert_eq!(
            family().set::<PaidForCare>(false).eval::<CareCredit>(),
            Ok(Money::ZERO)
        );
    }
}

#[test]
fn the_costs_must_have_been_paid_to_someone() {
    let gap = ["unsupported us.unhandled.unmatched_care of return/r1"];
    let family = || couple(2025, 60_000, 60_000);
    // The provider got 9,000.
    for (cents, stops) in [(899_900, false), (900_000, false), (900_001, true)] {
        let family = with_child(family(), "d1", young(2025), cents);
        let blocked = family.blocked::<Refund>();
        assert_eq!(blocked, if stops { &gap[..] } else { &[] });
    }
    let one = with_child(family(), "d1", young(2025), 500_000);
    let two = with_child(one, "d2", young(2025), 400_100);
    assert_eq!(two.blocked::<Refund>(), gap);
    let unpaid = with_child(family(), "d1", young(2025), 100)
        .set_on::<care_providers::Amount>("care_providers/c1", Money::ZERO);
    assert_eq!(unpaid.blocked::<Refund>(), gap);
}

#[test]
fn nobody_without_dependents_is_asked() {
    let alone = with_w2(filer(2025), "w1", Money::dollars(50_000), Money::ZERO)
        .set::<FilingStatus>(FilingStatus::Single)
        .set::<HasDependents>(false);
    assert_eq!(alone.blocked::<CareCredit>(), Vec::<String>::new());
    let unanswered = paid(alone, false);
    let unanswered = with_child(unanswered, "d1", young(2025), 0);
    assert_eq!(unanswered.eval::<CareCredit>(), Ok(Money::ZERO));
}

/// Benefits on the first W-2, and what the care cost in all.
fn with_benefits(scenario: Scenario, benefits: i64, incurred: i64) -> Scenario {
    scenario
        .set_on::<w2s::DependentCareBenefits>("w2s/w1", Money::cents(benefits))
        .set::<facts::CareCostsIncurred>(Money::cents(incurred))
        .set::<HasUnusualCareBenefits>(false)
}

#[test]
fn benefits_lower_the_limit() {
    for year in YEARS {
        // Benefits, what is left for one child and for two.
        for (benefits, one, two) in [
            (0, 3_000, 6_000),
            (1, 2_999, 5_999),
            (2_999, 1, 3_001),
            (3_000, 0, 3_000),
            (3_001, 0, 2_999),
            (5_000, 0, 1_000),
        ] {
            let family = with_child(couple(year, 60_000, 60_000), "d1", young(year), 400_000);
            let family = with_benefits(family, benefits * 100, 900_000);
            let limit = |family: &Scenario| family.eval::<LimitedCareCosts>();
            assert_eq!(limit(&family), Ok(Money::dollars(one)), "{benefits}");
            assert_eq!(
                family.eval::<crate::us::needs::Form2441>(),
                Ok(one > 0 || benefits > 0)
            );
            let family = with_child(family, "d2", young(year), 0);
            assert_eq!(
                limit(&family),
                Ok(Money::dollars(two.min(4_000))),
                "{benefits}"
            );
        }
    }
}

#[test]
fn taxable_benefits_stop_the_return() {
    let gap = ["unsupported us.unhandled.unusual_care_benefits of return/r1"];
    for year in YEARS {
        // The lower earner's pay, the benefits and what the care cost.
        for (pay, benefits, incurred, stops) in [
            (60_000, 499_999, 900_000, false),
            (60_000, 500_000, 900_000, false),
            (60_000, 500_100, 900_000, true),
            (60_000, 300_000, 299_900, true),
            (60_000, 300_000, 300_000, false),
            (3_000, 300_000, 900_000, false),
            (2_999, 300_000, 900_000, true),
        ] {
            let family = with_child(couple(year, 60_000, pay), "d1", young(year), 0);
            let family = with_benefits(family, benefits, incurred);
            let blocked = family.blocked::<Refund>();
            assert_eq!(blocked, if stops { &gap[..] } else { &[] }, "{benefits}");
        }
        let family = with_child(couple(year, 60_000, 60_000), "d1", young(year), 0);
        let family = with_benefits(family, 100_000, 100_000);
        let unusual = family.clone().set::<HasUnusualCareBenefits>(true);
        assert_eq!(unusual.blocked::<Refund>(), gap);
        assert_eq!(
            family.set::<PaidForCare>(false).blocked::<Refund>(),
            gap,
            "they weren't for any care"
        );
        let born = Date::new(year - 13, 1, 1).unwrap();
        let grown = with_child(couple(year, 60_000, 60_000), "d1", born, 0);
        let grown = with_benefits(grown, 100_000, 100_000);
        assert_eq!(grown.blocked::<Refund>(), gap);
    }
}

#[test]
fn both_spouses_benefits_are_added_before_rounding() {
    let family = with_child(couple(2025, 60_000, 60_000), "d1", young(2025), 0);
    let family = with_benefits(family, 250_050, 900_000)
        .set_on::<w2s::DependentCareBenefits>("w2s/w2", Money::cents(249_950));
    assert_eq!(family.eval::<CareBenefits>(), Ok(Money::dollars(5_000)));
    assert!(family.blocked::<Refund>().is_empty());
}

#[test]
fn a_childs_costs_leave_out_the_benefits() {
    let gap = ["unsupported us.unhandled.unmatched_care_benefits of return/r1"];
    // The care cost 3,890.35, and the benefits paid 1,240.60 of it.
    for (cost, stops) in [(264_975, false), (264_976, true), (389_035, true)] {
        let family = with_child(couple(2024, 60_000, 60_000), "d1", young(2024), cost);
        let family = with_benefits(family, 124_060, 389_035);
        let blocked = family.blocked::<Refund>();
        assert_eq!(blocked, if stops { &gap[..] } else { &[] }, "{cost}");
    }
}

#[test]
fn only_someone_with_benefits_is_asked_about_them() {
    let family = with_child(couple(2025, 60_000, 60_000), "d1", young(2025), 100_000);
    assert!(family.blocked::<Refund>().is_empty());
    let some = family.set_on::<w2s::DependentCareBenefits>("w2s/w1", Money::dollars(1));
    assert_eq!(
        some.blocked::<Refund>(),
        [
            "facts.care_costs_incurred of return/r1",
            "facts.has_unusual_care_benefits of return/r1"
        ]
    );
}

#[test]
fn the_providers_got_what_the_benefits_paid_too() {
    let gap = ["unsupported us.unhandled.unmatched_care of return/r1"];
    let provider = "care_providers/c1";
    // The plan paid 5,000 of the 8,640 that the care cost.
    for (amount, stops) in [(364_000, true), (863_999, true), (864_000, false)] {
        let family = with_child(couple(2025, 60_000, 60_000), "d1", young(2025), 364_000);
        let family = with_benefits(family, 500_000, 864_000)
            .set_on::<care_providers::Amount>(provider, Money::cents(amount));
        let blocked = family.blocked::<Refund>();
        assert_eq!(blocked, if stops { &gap[..] } else { &[] }, "{amount}");
    }
    // The plan paid for everything, and nobody says who got it.
    let family = with_child(couple(2025, 60_000, 60_000), "d1", young(2025), 0);
    let family = with_benefits(family, 300_000, 300_000)
        .set_on::<care_providers::Amount>(provider, Money::ZERO);
    assert_eq!(family.blocked::<Refund>(), gap);
}

#[test]
fn cents_dont_hide_costs_counted_twice() {
    let gap = ["unsupported us.unhandled.unmatched_care_benefits of return/r1"];
    // The benefits were 2,000.40, and the full cost was entered in whole dollars.
    for (cost, stops) in [(100_000, true), (1, true), (0, false)] {
        let family = with_child(couple(2025, 60_000, 60_000), "d1", young(2025), cost);
        let blocked = with_benefits(family, 200_040, 200_000).blocked::<Refund>();
        assert_eq!(blocked, if stops { &gap[..] } else { &[] }, "{cost}");
    }
}
