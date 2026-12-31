//! Every person, job and account here is invented.

use super::*;
use crate::engine::{EntityId, Fact};
use crate::facts::{HasAdjustments, benefit_forms, person::HasTaxedIraMoney};
use crate::scenario::Scenario;
use crate::us::needs::Form8606;
use crate::us::tests::{filer, married, with_retirement, with_student_loan, with_w2};
use crate::us::{Agi, StudentLoanDeduction};

const YEARS: [u16; 3] = [2023, 2024, 2025];
const ONE: &str = "person/p1";
const TWO: &str = "person/p2";

fn whole(dollars: i64) -> Money {
    Money::dollars(dollars)
}

fn dollars<F: Fact<Value = Money>>(scenario: &Scenario) -> Money {
    scenario.eval::<F>().unwrap()
}

/// Someone with one job, and this much in a traditional IRA.
fn saver(year: u16, wages: i64, plan: bool, amount: i64) -> Scenario {
    let job = with_w2(filer(year), "w1", whole(wages), Money::ZERO);
    put_in(job, ONE, amount).set_on::<w2s::RetirementPlan>("w2s/w1", plan)
}

fn put_in(scenario: Scenario, person: &str, amount: i64) -> Scenario {
    scenario
        .set::<PutMoneyInIra>(true)
        .set_on::<facts_person::IraContributions>(person, whole(amount))
        .set_on::<RothIraContributions>(person, Money::ZERO)
}

fn born(scenario: Scenario, person: &str, year: u16, month: u8, day: u8) -> Scenario {
    scenario.set_on::<BirthDate>(person, Date::new(year, month, day).unwrap())
}

fn stop(name: &str) -> Vec<String> {
    vec![format!("unsupported us.unhandled.{name} of return/r1")]
}

#[test]
fn nobody_else_is_asked_more() {
    for year in YEARS {
        let none = with_w2(filer(year), "w1", whole(60_000), Money::ZERO);
        assert_eq!(dollars::<IraDeduction>(&none), Money::ZERO);
    }
    let yes = with_w2(filer(2025), "w1", whole(60_000), Money::ZERO).set::<PutMoneyInIra>(true);
    assert_eq!(
        yes.blocked::<IraDeduction>(),
        [
            "facts.person.ira_contributions of person/p1",
            "facts.person.roth_ira_contributions of person/p1"
        ]
    );
    // It could all be in a Roth IRA, which has the same limit.
    let roth = yes.set::<facts_person::IraContributions>(Money::ZERO);
    assert_eq!(
        roth.blocked::<IraDeduction>(),
        ["facts.person.roth_ira_contributions of person/p1"]
    );
}

#[test]
fn the_limit_depends_on_age() {
    for (year, limit) in [(2023, 6_500), (2024, 7_000), (2025, 7_000)] {
        for (extra, most) in [(0, limit), (1_000, limit + 1_000)] {
            // They turn 50 on the last day of the year, or the day after New Year.
            let at = |amount| {
                let scenario = saver(year, 300_000, false, amount);
                if extra == 0 {
                    born(scenario, ONE, year - 49, 1, 2)
                } else {
                    born(scenario, ONE, year - 50, 12, 31)
                }
            };
            for amount in [most - 1, most] {
                assert_eq!(dollars::<IraDeduction>(&at(amount)), whole(amount));
            }
            assert_eq!(at(most + 1).blocked::<IraDeduction>(), stop("excess_ira"));
        }
        // On New Year's Day itself, nobody says which it is.
        let unclear = born(saver(year, 60_000, false, 100), ONE, year - 49, 1, 1);
        assert_eq!(unclear.blocked::<IraDeduction>(), stop("unusual_ira"));
    }
}

#[test]
fn both_kinds_of_ira_share_the_limit() {
    let roth =
        |amount| saver(2025, 60_000, false, 4_000).set::<RothIraContributions>(whole(amount));
    assert_eq!(dollars::<IraDeduction>(&roth(3_000)), whole(4_000));
    assert_eq!(roth(3_001).blocked::<IraDeduction>(), stop("excess_ira"));
    // The usual worksheet isn't for a couple when one of them has both.
    let couple = put_in(married(saver(2025, 60_000, false, 4_000)), TWO, 0);
    assert_eq!(dollars::<IraDeduction>(&couple), whole(4_000));
    let both = couple.set_on::<RothIraContributions>(ONE, whole(1));
    assert_eq!(both.blocked::<IraDeduction>(), stop("unusual_ira"));
}

#[test]
fn cents_never_put_anyone_over() {
    let pay = Money::cents(499_960);
    let all =
        with_w2(filer(2025), "w1", pay, Money::ZERO).set_on::<w2s::RetirementPlan>("w2s/w1", false);
    let all = put_in(all, ONE, 0).set::<facts_person::IraContributions>(pay);
    assert_eq!(dollars::<IraDeduction>(&all), whole(5_000));
    let two = saver(2025, 60_000, false, 0)
        .set::<facts_person::IraContributions>(Money::cents(350_050))
        .set::<RothIraContributions>(Money::cents(349_950));
    assert_eq!(dollars::<IraDeduction>(&two), whole(3_501));
    let over = two.set::<RothIraContributions>(Money::cents(349_951));
    assert_eq!(over.blocked::<IraDeduction>(), stop("excess_ira"));
}

#[test]
fn pay_limits_it_too() {
    assert_eq!(
        dollars::<IraDeduction>(&saver(2025, 3_000, false, 3_000)),
        whole(3_000)
    );
    let over = saver(2025, 3_000, false, 3_001);
    assert_eq!(over.blocked::<IraDeduction>(), stop("excess_ira"));
    for (wages, works) in [(13_999, false), (14_000, true), (14_001, true)] {
        let couple = put_in(married(saver(2025, wages, false, 7_000)), TWO, 7_000);
        if works {
            // One spouse's pay is enough for both.
            assert_eq!(dollars::<IraDeduction>(&couple), whole(14_000));
        } else {
            assert_eq!(couple.blocked::<IraDeduction>(), stop("unusual_ira"));
        }
    }
}

#[test]
fn the_higher_earner_can_only_use_their_own_pay() {
    let couple = |first, second, amounts: (i64, i64)| {
        let couple = married(saver(2025, first, false, amounts.0));
        let couple = with_w2(couple, "w2", whole(second), Money::ZERO)
            .set_on::<w2s::Owner>("w2s/w2", EntityId::new("p2").unwrap())
            .set_on::<w2s::RetirementPlan>("w2s/w2", false);
        born(put_in(couple, TWO, amounts.1), ONE, 1970, 5, 5)
    };
    // Their limits come to 15,000, and so does their pay. The first could put in 8,000 at their age.
    let scenario = couple(7_600, 7_400, (7_600, 7_000));
    assert_eq!(dollars::<IraDeduction>(&scenario), whole(14_600));
    let over = couple(7_600, 7_400, (7_601, 7_000));
    assert_eq!(over.blocked::<IraDeduction>(), stop("excess_ira"));
    // The one who earned less can use the other's.
    let scenario = couple(3_000, 12_000, (8_000, 7_000));
    assert_eq!(dollars::<IraDeduction>(&scenario), whole(15_000));
}

#[test]
fn too_much_in_a_roth_ira_stops_too() {
    let roth = |wages, amount| saver(2025, wages, false, 0).set::<RothIraContributions>(amount);
    for (wages, cents, stops) in [
        (60_000, 700_000, false),
        (60_000, 700_001, true),
        (3_000, 300_000, false),
        (3_000, 300_001, true),
    ] {
        let found = roth(wages, Money::cents(cents)).blocked::<IraDeduction>();
        assert_eq!(
            found,
            if stops { stop("excess_ira") } else { vec![] },
            "{cents}"
        );
    }
    // One spouse's pay can be enough for both, but not twice.
    for (wages, stops) in [(14_000, false), (13_999, true)] {
        let couple = put_in(married(roth(wages, whole(7_000))), TWO, 0)
            .set_on::<RothIraContributions>(TWO, whole(7_000));
        let found = couple.blocked::<IraDeduction>();
        assert_eq!(
            found,
            if stops { stop("excess_ira") } else { vec![] },
            "{wages}"
        );
    }
}

/// The most that this person can deduct at each income.
fn at<const N: usize>(scenario: &Scenario, person: &str, rows: [(i64, i64); N]) {
    for (income, most) in rows {
        let scenario = scenario.clone().set::<TotalIncome>(whole(income));
        let found = scenario
            .eval_on::<person::MostIraDeduction>(person)
            .unwrap();
        assert_eq!(found, whole(most), "{income}");
    }
}

#[test]
fn a_plan_at_work_and_income_lower_it() {
    // One dollar over 10 x 0.70 = 7 rounds up to 10, and the least is 200.
    let young = saver(2025, 60_000, true, 1);
    let rows = [
        (78_999, 7_000),
        (79_000, 7_000),
        (79_001, 7_000),
        (80_001, 6_300),
        (84_000, 3_500),
        (88_714, 210),
        (88_715, 200),
        (88_999, 200),
        (89_000, 0),
        (89_001, 0),
    ];
    at(&young, ONE, rows);
    let alone = young
        .clone()
        .set::<FilingStatus>(FilingStatus::HeadOfHousehold);
    at(&alone, ONE, [(79_000, 7_000), (84_000, 3_500), (89_000, 0)]);
    let older = born(young, ONE, 1970, 5, 5);
    at(&older, ONE, [(79_000, 8_000), (84_000, 4_000), (89_000, 0)]);
    for (year, end, half) in [(2023, 83_000, 3_250), (2024, 87_000, 3_500)] {
        let scenario = saver(year, 60_000, true, 1);
        at(
            &scenario,
            ONE,
            [(end - 5_000, half), (end - 1, 200), (end, 0)],
        );
    }
}

#[test]
fn a_spouse_with_a_plan() {
    for (year, own, spouse, most) in [
        (2023, 136_000, 228_000, 6_500),
        (2024, 143_000, 240_000, 7_000),
        (2025, 146_000, 246_000, 7_000),
    ] {
        // Only the first one has a plan.
        let couple = put_in(married(saver(year, 60_000, true, 1)), TWO, 1);
        let half = most / 2;
        let rows = [
            (own - 20_000, most),
            (own - 10_000, half),
            (own - 1, 200),
            (own, 0),
        ];
        at(&couple, ONE, rows);
        let rows = [
            (spouse - 10_000, most),
            (spouse - 5_000, half),
            (spouse - 1, 200),
            (spouse, 0),
        ];
        at(&couple, TWO, rows);
        let older = born(couple, TWO, 1960, 5, 5);
        at(&older, TWO, [(spouse - 5_000, half + 500)]);
        // With no plan at all, income doesn't matter.
        let neither = put_in(married(saver(year, 60_000, false, 1)), TWO, 1);
        at(&neither, ONE, [(900_000, most)]);
    }
    let survivor = saver(2025, 60_000, true, 1).set::<FilingStatus>(FilingStatus::SurvivingSpouse);
    at(&survivor, ONE, [(136_000, 3_500)]);
}

#[test]
fn what_cannot_be_deducted_needs_a_form() {
    let some = saver(2025, 84_000, true, 5_000);
    assert_eq!(dollars::<IraDeduction>(&some), whole(3_500));
    assert_eq!(dollars::<person::NondeductibleIra>(&some), whole(1_500));
    assert_eq!(some.eval::<Form8606>(), Ok(true));
    assert_eq!(dollars::<Agi>(&some), whole(80_500));
    let all = saver(2025, 84_000, true, 3_500);
    assert_eq!(all.eval::<Form8606>(), Ok(false));

    // Money taken out in the same year is partly untaxed.
    let pay = |scenario, ira| {
        with_retirement(scenario, "r1", whole(1_000))
            .set_on::<Ira>("retirement_forms/r1", ira)
            .set::<HasTaxedIraMoney>(false)
    };
    // The payment is income too, so 1,000 x 0.70 less can be deducted.
    let paid = pay(some.clone(), true);
    assert_eq!(dollars::<IraDeduction>(&paid), whole(2_800));
    assert_eq!(paid.blocked::<Agi>(), stop("nondeductible_ira_and_payment"));
    assert!(pay(some, false).eval::<Agi>().is_ok());
}

#[test]
fn benefits_need_another_worksheet() {
    let about = "benefit_forms/b1";
    let scenario = saver(2025, 60_000, false, 1_000)
        .add(about)
        .set_on::<benefit_forms::Owner>(about, EntityId::new("p1").unwrap())
        .set::<Benefits>(whole(9_000));
    assert_eq!(scenario.blocked::<IraDeduction>(), stop("unusual_ira"));
}

#[test]
fn income_leaves_out_other_adjustments() {
    let scenario = saver(2025, 90_000, true, 7_000)
        .set::<HasAdjustments>(false)
        .set::<Adjustments>(whole(6_000));
    // 90,000 - 6,000 is 5,000 below the end.
    assert_eq!(dollars::<IraDeduction>(&scenario), whole(3_500));
}

// The deduction for student loans comes after this one.
#[test]
fn it_raises_the_deduction_for_student_loans() {
    let before = with_student_loan(saver(2025, 92_000, false, 0), "s1", whole(1_500));
    // 7,000 over 85,000 of a range of 15,000 loses 0.467.
    assert_eq!(dollars::<StudentLoanDeduction>(&before), whole(799));
    let after = put_in(before, ONE, 7_000);
    assert_eq!(dollars::<StudentLoanDeduction>(&after), whole(1_500));
}
