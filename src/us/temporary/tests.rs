//! Every person, job and car here is invented.

use super::*;
use crate::engine::EntityId;
use crate::facts::person::SsnValidForWork;
use crate::scenario::Scenario;
use crate::us::needs::Schedule1a;
use crate::us::tests::{married, with_w2, worker};

fn dollars<F: Fact<Value = Money>>(scenario: &Scenario) -> i64 {
    let amount = scenario.eval::<F>().unwrap();
    let whole = amount.round(RoundTo::Dollar, Rounding::HalfUp);
    assert_eq!(amount, whole, "isn't in whole dollars");
    amount.to_string().trim_end_matches(".00").parse().unwrap()
}

fn tipped(scenario: Scenario, w2: &str, cents: i64) -> Scenario {
    scenario
        .set::<HadTips>(true)
        .set_on::<w2s::QualifiedTips>(w2, Money::cents(cents))
}

fn overtime(scenario: Scenario, w2: &str, cents: i64) -> Scenario {
    scenario
        .set::<HadOvertime>(true)
        .set_on::<w2s::QualifiedOvertime>(w2, Money::cents(cents))
}

fn loan(scenario: Scenario, name: &str, qualifies: bool, cents: i64) -> Scenario {
    let about = &format!("car_loans/{name}");
    scenario
        .set::<PaidCarLoanInterest>(true)
        .set::<car_loans::Complete>(true)
        .add(about)
        .set_on::<car_loans::Owner>(about, EntityId::new("p1").unwrap())
        .set_on::<car_loans::Vin>(about, "00000000000000000".to_owned())
        .set_on::<car_loans::Qualifies>(about, qualifies)
        .set_on::<car_loans::Interest>(about, Money::cents(cents))
}

fn with_second_job(scenario: Scenario, owner: &str, employer: &str) -> Scenario {
    with_w2(scenario, "w2", Money::dollars(20_000), Money::ZERO)
        .set_on::<w2s::Owner>("w2s/w2", EntityId::new(owner).unwrap())
        .set_on::<w2s::EmployerEin>("w2s/w2", employer.to_owned())
}

const ONE: &str = "00-0000001";

fn one_job() -> Scenario {
    worker(2025).set_on::<w2s::EmployerEin>("w2s/w1", ONE.to_owned())
}

#[test]
fn nobody_without_them_is_asked_more() {
    let none = Scenario::new(2025)
        .set::<crate::facts::HasSelfEmployment>(false)
        .set::<HadTips>(false)
        .set::<HadOvertime>(false)
        .set::<PaidCarLoanInterest>(false)
        .set::<FilingStatus>(FilingStatus::Single)
        .set::<Agi>(Money::dollars(500_000));
    assert_eq!(dollars::<TemporaryDeductions>(&none), 0);
    // Without an answer, it isn't zero.
    let open = Scenario::new(2025)
        .set::<crate::facts::HasSelfEmployment>(false)
        .set::<HadOvertime>(false)
        .set::<PaidCarLoanInterest>(false);
    let blocked = open.blocked::<TemporaryDeductions>();
    assert!(blocked.contains(&"facts.had_tips of return/r1".to_owned()));
}

#[test]
fn a_yes_asks_about_each_job_and_loan() {
    let yes = worker(2025).set::<HadTips>(true).set::<HadOvertime>(true);
    let blocked = yes.blocked::<TemporaryDeductions>();
    assert!(blocked.contains(&"facts.w2s.qualified_tips of w2s/w1".to_owned()));
    assert!(blocked.contains(&"facts.w2s.qualified_overtime of w2s/w1".to_owned()));
    let loan = worker(2025).set::<PaidCarLoanInterest>(true);
    assert_eq!(
        loan.blocked::<CarLoanInterest>(),
        ["facts.car_loans.complete of household"]
    );
}

#[test]
fn only_a_number_that_is_valid_for_work_counts() {
    let both = overtime(tipped(one_job(), "w2s/w1", 100_000), "w2s/w1", 50_000);
    assert_eq!(dollars::<TemporaryDeductions>(&both), 1_500);
    let invalid = both.set::<SsnValidForWork>(false);
    assert_eq!(dollars::<TemporaryDeductions>(&invalid), 0);
    // It doesn't matter to someone who has none.
    let one = Scenario::new(2025)
        .set::<crate::facts::HasSelfEmployment>(false)
        .set::<w2s::Complete>(true);
    let one = with_w2(one, "w1", Money::dollars(9_000), Money::ZERO);
    let zero = tipped(one, "w2s/w1", 0);
    assert_eq!(dollars::<QualifiedTips>(&zero), 0);

    // On a joint return, only the spouse with a valid number counts.
    let couple = with_second_job(married(one_job()), "p2", "00-0000002");
    let couple = tipped(tipped(couple, "w2s/w1", 100_000), "w2s/w2", 30_000);
    assert_eq!(dollars::<TipsDeduction>(&couple), 1_300);
    let couple = couple.set_on::<SsnValidForWork>("person/p2", false);
    assert_eq!(dollars::<TipsDeduction>(&couple), 1_000);
}

#[test]
fn tips_from_several_employers_skip_a_line() {
    let one = tipped(one_job(), "w2s/w1", 100_040);
    assert_eq!(dollars::<TipsFromOneEmployer>(&one), 1_000);
    for (employer, first_line) in [("000000001", 1_001), ("00-0000002", 0)] {
        let two = tipped(with_second_job(one.clone(), "p1", employer), "w2s/w2", 40);
        assert_eq!(dollars::<TipsFromOneEmployer>(&two), first_line);
        // The cents are added first: 1,000.40 + 0.40.
        assert_eq!(dollars::<QualifiedTips>(&two), 1_001);
    }
    let other = with_second_job(one, "p1", "00-0000002");
    let other = tipped(other, "w2s/w2", 0);
    assert_eq!(dollars::<TipsFromOneEmployer>(&other), 1_000);
}

/// Income and what is left of the deduction.
type Rows<'a> = &'a [(i64, i64)];

fn at_each_income<F: Fact<Value = Money>>(scenario: &Scenario, status: FilingStatus, rows: Rows) {
    for (agi, left) in rows {
        let scenario = scenario
            .clone()
            .set::<FilingStatus>(status)
            .set::<Agi>(Money::dollars(*agi));
        assert_eq!(dollars::<F>(&scenario), *left, "{status:?} {agi}");
    }
}

const ALONE: [FilingStatus; 3] = [
    FilingStatus::Single,
    FilingStatus::HeadOfHousehold,
    FilingStatus::SurvivingSpouse,
];

#[test]
fn tips_limits() {
    // The limit is the same for everyone.
    for (tips, full) in [(24_999, 24_999), (25_000, 25_000), (25_001, 25_000)] {
        let scenario = tipped(one_job(), "w2s/w1", tips * 100);
        for status in [FilingStatus::Single, FilingStatus::MarriedJoint] {
            at_each_income::<TipsDeduction>(&scenario, status, &[(60_000, full)]);
        }
    }
    // Only a full $1,000 over takes anything off.
    let scenario = tipped(one_job(), "w2s/w1", 100_000);
    for status in ALONE {
        at_each_income::<TipsDeduction>(
            &scenario,
            status,
            &[
                (149_999, 1_000),
                (150_000, 1_000),
                (150_999, 1_000),
                (151_000, 900),
                (151_001, 900),
                (159_999, 100),
                (160_000, 0),
                (400_000, 0),
            ],
        );
    }
    let rows = [(300_999, 1_000), (301_000, 900), (310_000, 0)];
    at_each_income::<TipsDeduction>(&scenario, FilingStatus::MarriedJoint, &rows);
}

#[test]
fn overtime_limits() {
    for (pay, alone, joint) in [
        (12_499, 12_499, 12_499),
        (12_500, 12_500, 12_500),
        (12_501, 12_500, 12_501),
        (24_999, 12_500, 24_999),
        (25_000, 12_500, 25_000),
        (25_001, 12_500, 25_000),
    ] {
        let scenario = overtime(one_job(), "w2s/w1", pay * 100);
        for status in ALONE {
            at_each_income::<OvertimeDeduction>(&scenario, status, &[(60_000, alone)]);
        }
        let status = FilingStatus::MarriedJoint;
        at_each_income::<OvertimeDeduction>(&scenario, status, &[(60_000, joint)]);
    }
    let scenario = overtime(one_job(), "w2s/w1", 100_000);
    for status in ALONE {
        let rows = [
            (150_000, 1_000),
            (150_999, 1_000),
            (151_000, 900),
            (160_000, 0),
        ];
        at_each_income::<OvertimeDeduction>(&scenario, status, &rows);
    }
    let rows = [
        (300_000, 1_000),
        (300_999, 1_000),
        (301_000, 900),
        (310_000, 0),
    ];
    at_each_income::<OvertimeDeduction>(&scenario, FilingStatus::MarriedJoint, &rows);
}

#[test]
fn car_loan_limits() {
    for (interest, full) in [(9_999, 9_999), (10_000, 10_000), (10_001, 10_000)] {
        let scenario = loan(one_job(), "c1", true, interest * 100);
        for status in [FilingStatus::Single, FilingStatus::MarriedJoint] {
            at_each_income::<CarLoanDeduction>(&scenario, status, &[(60_000, full)]);
        }
    }
    // Here even $1 over takes off a whole step.
    let scenario = loan(one_job(), "c1", true, 100_000);
    for status in ALONE {
        at_each_income::<CarLoanDeduction>(
            &scenario,
            status,
            &[
                (99_999, 1_000),
                (100_000, 1_000),
                (100_001, 800),
                (101_000, 800),
                (101_001, 600),
                (104_000, 200),
                (104_001, 0),
            ],
        );
    }
    let rows = [(200_000, 1_000), (200_001, 800), (204_001, 0)];
    at_each_income::<CarLoanDeduction>(&scenario, FilingStatus::MarriedJoint, &rows);
}

#[test]
fn only_loans_that_qualify_count() {
    let loans = loan(one_job(), "c1", true, 50_040);
    let loans = loan(loans, "c2", true, 20_040);
    // 500.40 + 200.40.
    assert_eq!(dollars::<CarLoanInterest>(&loans), 701);
    let used = loan(loans.clone(), "c3", false, 90_000);
    assert_eq!(dollars::<CarLoanInterest>(&used), 701);
    // Nobody needs the interest on one that doesn't.
    let open = loans
        .add("car_loans/c3")
        .set_on::<car_loans::Owner>("car_loans/c3", EntityId::new("p1").unwrap())
        .set_on::<car_loans::Qualifies>("car_loans/c3", false);
    assert_eq!(dollars::<CarLoanInterest>(&open), 701);
}

#[test]
fn they_lower_taxable_income_and_need_the_schedule() {
    let before = one_job();
    assert_eq!(before.eval::<Schedule1a>(), Ok(false));
    let after = loan(
        overtime(tipped(one_job(), "w2s/w1", 100_000), "w2s/w1", 20_000),
        "c1",
        true,
        3_000,
    );
    assert_eq!(after.eval::<Schedule1a>(), Ok(true));
    let taxable = dollars::<crate::us::TaxableIncome>;
    assert_eq!(taxable(&before) - taxable(&after), 1_230);
}

// The same answers change nothing in a year without the deduction.
#[test]
fn earlier_years_have_none() {
    for year in [2023, 2024] {
        let taxable = |scenario: &Scenario| dollars::<crate::us::TaxableIncome>(scenario);
        let tips = tipped(worker(year), "w2s/w1", 100_000);
        assert_eq!(taxable(&tips), taxable(&worker(year)));
    }
}
