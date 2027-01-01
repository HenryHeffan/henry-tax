//! Every person and amount here is invented.

use super::*;
use crate::engine::{Date, EntityId, Fact};
use crate::scenario::Scenario;
use crate::us::tests::{filer, married, with_w2};
use crate::us::{ChildCredits, Refund, SavingsCredit, Schedule3Credits, TaxForSavingsCredit};

const YEARS: [u16; 3] = [2023, 2024, 2025];
const ONE: &str = "students/s1";

fn whole(dollars: i64) -> Money {
    Money::dollars(dollars)
}

/// Someone who can have the American opportunity credit, with tuition of this many cents.
fn student(scenario: Scenario, name: &str, cents: i64) -> Scenario {
    let about = &format!("students/{name}");
    scenario
        .set::<PaidForCollege>(true)
        .set::<HasUnusualEducation>(false)
        .set::<students::Complete>(true)
        .add(about)
        .set_on::<students::Owner>(about, EntityId::new("p1").unwrap())
        .set_on::<students::Tuition>(about, Money::cents(cents))
        .set_on::<students::Books>(about, Money::ZERO)
        .set_on::<students::Help>(about, Money::ZERO)
        .set_on::<students::ClaimedFourTimes>(about, false)
        .set_on::<students::HalfTimeForDegree>(about, true)
        .set_on::<students::FinishedFourYears>(about, false)
        .set_on::<students::DrugFelony>(about, false)
        .set_on::<students::Unusual>(about, false)
}

fn working(year: u16, wages: i64) -> Scenario {
    with_w2(filer(year), "w1", whole(wages), Money::ZERO)
}

fn credit<F: Fact<Value = Money>>(scenario: &Scenario) -> Money {
    scenario.eval::<F>().unwrap()
}

/// Only for the lifetime learning credit.
fn graduate(scenario: Scenario, name: &str) -> Scenario {
    scenario.set_on::<students::FinishedFourYears>(&format!("students/{name}"), true)
}

#[test]
fn the_first_2000_count_in_full_and_a_quarter_of_the_next() {
    for year in YEARS {
        for (cents, expected) in [
            (0, 0),
            (199_900, 1_999),
            (200_000, 2_000),
            (200_100, 2_000),
            (200_200, 2_001),
            (399_900, 2_500),
            (399_700, 2_499),
            (400_000, 2_500),
            (400_100, 2_500),
            (1_000_000, 2_500),
            // Cents only count toward the rounded total.
            (199_949, 1_999),
            (199_950, 2_000),
        ] {
            let scenario = student(working(year, 60_000), "s1", cents);
            assert_eq!(
                credit::<OpportunityCredit>(&scenario),
                whole(expected),
                "{cents}"
            );
        }
    }
}

#[test]
fn books_count_and_help_does_not() {
    let scenario = student(working(2025, 60_000), "s1", 100_050)
        .set_on::<students::Books>(ONE, Money::cents(60_020))
        .set_on::<students::Help>(ONE, Money::cents(50_010));
    // 1,000.50 + 600.20 - 500.10 is 1,100.60.
    assert_eq!(credit::<OpportunityCredit>(&scenario), whole(1_101));
    // The other credit leaves out books: 1,000.50 - 500.10 is 500.40, and a fifth of 500 is 100.
    assert_eq!(
        credit::<LifetimeCredit>(&graduate(scenario.clone(), "s1")),
        whole(100)
    );
    let covered = scenario.set_on::<students::Help>(ONE, whole(5_000));
    assert_eq!(credit::<OpportunityCredit>(&covered), Money::ZERO);
    assert_eq!(covered.eval::<needs::Form8863>(), Ok(false));
}

#[test]
fn each_question_decides_which_credit_it_is() {
    let first = student(working(2025, 60_000), "s1", 100_000);
    assert_eq!(credit::<OpportunityCredit>(&first), whole(1_000));
    assert_eq!(credit::<LifetimeCredit>(&first), Money::ZERO);
    for other in [
        first
            .clone()
            .set_on::<students::ClaimedFourTimes>(ONE, true),
        first
            .clone()
            .set_on::<students::HalfTimeForDegree>(ONE, false),
        graduate(first.clone(), "s1"),
        first.set_on::<students::DrugFelony>(ONE, true),
    ] {
        assert_eq!(credit::<OpportunityCredit>(&other), Money::ZERO);
        assert_eq!(credit::<LifetimeCredit>(&other), whole(200));
    }
}

#[test]
fn everyone_shares_the_limit_of_the_lifetime_credit() {
    for year in YEARS {
        for (first, second, expected) in [
            (5_000, 4_999, 2_000),
            (5_000, 4_995, 1_999),
            (5_000, 5_000, 2_000),
            (5_000, 5_001, 2_000),
        ] {
            let two = student(working(year, 60_000), "s1", first * 100);
            let two = graduate(graduate(student(two, "s2", second * 100), "s1"), "s2")
                .set::<ListsStudentTwice>(false);
            assert_eq!(credit::<LifetimeCredit>(&two), whole(expected), "{second}");
        }
    }
}

#[test]
fn income_shrinks_both_credits() {
    use FilingStatus::{HeadOfHousehold, MarriedJoint, Single, SurvivingSpouse};
    for year in YEARS {
        for (status, limit, range) in [
            (Single, 90_000, 10_000),
            (HeadOfHousehold, 90_000, 10_000),
            (SurvivingSpouse, 90_000, 10_000),
            (MarriedJoint, 180_000, 20_000),
        ] {
            let at = |agi: i64| {
                let scenario = student(filer(year), "s1", 400_000)
                    .set::<FilingStatus>(status)
                    .set::<Agi>(whole(agi));
                scenario.eval::<EducationCreditRate>().unwrap()
            };
            let one = Rate::ratio(whole(1), whole(1), 3, Rounding::HalfUp).unwrap();
            let part = |dollars| Rate::ratio(whole(dollars), whole(range), 3, Rounding::HalfUp);
            assert_eq!(at(limit - range - 1), one);
            assert_eq!(at(limit - range), one);
            // A few dollars are less than a thousandth.
            assert_eq!(at(limit - range + 1), one);
            assert_eq!(
                at(limit - range + range / 1_000),
                part(range - range / 1_000).unwrap()
            );
            assert_eq!(at(limit - range / 2), part(range / 2).unwrap());
            assert_eq!(at(limit), Rate::ZERO);
            assert_eq!(at(limit + 1), Rate::ZERO);
        }
    }
}

#[test]
fn nobody_over_the_limit_is_asked_more() {
    let over = working(2025, 90_000).set::<PaidForCollege>(true);
    assert_eq!(over.blocked::<Refund>(), Vec::<String>::new());
    let under = working(2025, 89_000).set::<PaidForCollege>(true);
    let missing = under.blocked::<Refund>();
    assert!(
        missing.contains(&"facts.has_unusual_education of return/r1".to_owned()),
        "{missing:?}"
    );
}

#[test]
fn forty_percent_can_be_refunded() {
    for year in YEARS {
        // No pay, so no tax and no earned income credit.
        let scenario = student(working(year, 0), "s1", 400_000);
        assert_eq!(
            credit::<RefundableOpportunityCredit>(&scenario),
            whole(1_000)
        );
        assert_eq!(
            credit::<NonrefundableOpportunityCredit>(&scenario),
            whole(1_500)
        );
        assert_eq!(credit::<EducationCredits>(&scenario), Money::ZERO);
        assert_eq!(credit::<Refund>(&scenario), whole(1_000));
        assert_eq!(scenario.eval::<needs::Form8863>(), Ok(true));
    }
}

#[test]
fn young_people_with_little_support_of_their_own_get_no_refund() {
    for year in YEARS {
        let born = |born: Date| {
            student(working(year, 40_000), "s1", 400_000).set_on::<BirthDate>("person/p1", born)
        };
        let day = |back: u16, month, day| Date::new(year - back, month, day).unwrap();
        // 24 at the end of the year: nobody asks.
        let old = born(day(24, 12, 31));
        assert_eq!(old.eval::<LosesRefundableEducationCredit>(), Ok(false));
        let young = born(day(23, 1, 2));
        assert_eq!(
            young.blocked::<LosesRefundableEducationCredit>(),
            ["facts.little_own_support of return/r1"]
        );
        let young = young.set::<LittleOwnSupport>(true);
        assert_eq!(credit::<RefundableOpportunityCredit>(&young), Money::ZERO);
        assert_eq!(
            credit::<NonrefundableOpportunityCredit>(&young),
            whole(2_500)
        );
        let own = young.set::<LittleOwnSupport>(false);
        assert_eq!(credit::<RefundableOpportunityCredit>(&own), whole(1_000));
        // On January 1, it only matters if they would lose it.
        let unclear = born(day(23, 1, 1)).set::<LittleOwnSupport>(false);
        assert_eq!(
            credit::<RefundableOpportunityCredit>(&unclear),
            whole(1_000)
        );
        assert_eq!(
            unclear.set::<LittleOwnSupport>(true).blocked::<Refund>(),
            ["unsupported us.unhandled.unclear_student_age of return/r1"]
        );
        // The same goes for 18 and 19, but not for the years between, or the day after.
        for (back, month_day, stops) in [
            (17, (1, 1), true),
            (18, (1, 1), true),
            (16, (1, 1), false),
            (19, (1, 1), false),
            (17, (1, 2), false),
            (18, (1, 2), false),
        ] {
            let other = born(day(back, month_day.0, month_day.1)).set::<LittleOwnSupport>(true);
            assert_eq!(
                other.eval::<found::UnclearStudentAge>(),
                Ok(stops),
                "{back}"
            );
        }
    }
}

#[test]
fn a_couple_or_a_graduate_is_never_asked_about_support() {
    let young = |scenario: Scenario| {
        scenario.set_on::<BirthDate>("person/p1", Date::new(2004, 5, 5).unwrap())
    };
    let couple = young(student(
        with_w2(married(filer(2025)), "w1", whole(60_000), Money::ZERO),
        "s1",
        400_000,
    ));
    assert_eq!(credit::<RefundableOpportunityCredit>(&couple), whole(1_000));
    let graduate = young(graduate(
        student(working(2025, 40_000), "s1", 100_000),
        "s1",
    ));
    assert_eq!(graduate.blocked::<Refund>(), Vec::<String>::new());
}

#[test]
fn unusual_costs_stop_the_return() {
    let stop = ["unsupported us.unhandled.unusual_education of return/r1"];
    let fine = student(working(2025, 60_000), "s1", 100_000);
    let one = fine.clone().set_on::<students::Unusual>(ONE, true);
    assert_eq!(one.blocked::<Refund>(), stop);
    let all = fine.set::<HasUnusualEducation>(true);
    assert_eq!(all.blocked::<Refund>(), stop);
    // Not if income is too high for any credit.
    let rich = student(working(2025, 95_000), "s1", 100_000).set_on::<students::Unusual>(ONE, true);
    assert_eq!(rich.blocked::<Refund>(), Vec::<String>::new());
}

#[test]
fn it_comes_before_the_credit_for_saving() {
    // 22,000 less the standard deduction leaves a little tax, which this credit uses up.
    let scenario = student(working(2025, 22_000), "s1", 400_000);
    let tax = credit::<TaxBeforeCredits>(&scenario);
    assert!(Money::ZERO < tax && tax < whole(1_500));
    assert_eq!(credit::<EducationCredits>(&scenario), tax);
    assert_eq!(credit::<TaxForSavingsCredit>(&scenario), Money::ZERO);
    assert_eq!(credit::<SavingsCredit>(&scenario), Money::ZERO);
    assert_eq!(credit::<Schedule3Credits>(&scenario), tax);
    assert_eq!(credit::<ChildCredits>(&scenario), Money::ZERO);
}

#[test]
fn one_dollar_below_the_limit_the_form_still_starts() {
    let scenario = student(working(2025, 89_999), "s1", 400_000);
    assert_eq!(
        credit::<OpportunityCreditBeforeIncome>(&scenario),
        whole(2_500)
    );
    assert_eq!(credit::<OpportunityCredit>(&scenario), Money::ZERO);
    assert_eq!(scenario.eval::<needs::Form8863>(), Ok(false));
}

#[test]
fn a_list_of_several_must_not_have_anyone_twice() {
    let two = student(student(working(2025, 60_000), "s1", 100_000), "s2", 100_000);
    assert_eq!(
        two.blocked::<Refund>(),
        ["facts.lists_student_twice of return/r1"]
    );
    let fine = two.clone().set::<ListsStudentTwice>(false);
    assert_eq!(credit::<OpportunityCredit>(&fine), whole(2_000));
    assert_eq!(
        two.set::<ListsStudentTwice>(true).blocked::<Refund>(),
        ["unsupported us.unhandled.unusual_education of return/r1"]
    );
}

#[test]
fn only_whoever_claims_a_student_gets_the_credit() {
    for year in YEARS {
        let claimed = student(working(year, 30_000), "s1", 400_000)
            .set::<crate::facts::person::CanBeClaimed>(true);
        let asked = claimed.blocked::<Refund>();
        assert_eq!(asked, ["facts.is_claimed of return/r1"], "{year}");
        let is = |yes| claimed.clone().set::<crate::facts::IsClaimed>(yes);
        assert_eq!(credit::<OpportunityCredit>(&is(true)), Money::ZERO);
        assert_eq!(credit::<LifetimeCosts>(&is(true)), Money::ZERO);
        assert_eq!(credit::<OpportunityCredit>(&is(false)), whole(2_500));
    }
}
