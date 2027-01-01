//! Tests for Schedule 1.

use super::*;
use crate::engine::EntityId;
use crate::facts::{State, person};
use crate::scenario::Scenario;
use crate::us::tests::{married, with_interest, with_student_loan, with_unemployment, worker};
use crate::us::{
    Agi, IncomeForBenefits, InvestmentDeductions, NetInvestmentIncome, Refund, StandardDeduction,
    StateIncomeTaxPaid, TaxableInterest, WithheldOn1099s, needs,
};

const YEARS: [u16; 3] = [2023, 2024, 2025];

/// A return whose only income is unemployment, with interest paid on a student loan.
fn borrower(year: u16, income: i64, interest: Money) -> Scenario {
    let wages = worker(year).eval::<TotalIncome>().unwrap();
    let rest = Money::dollars(income) - wages;
    with_student_loan(with_unemployment(worker(year), "u1", rest), "s1", interest)
}

#[test]
fn unemployment_is_income() {
    for year in YEARS {
        let usual = worker(year);
        assert_eq!(usual.eval::<needs::Schedule1>(), Ok(false));
        let paid = with_unemployment(worker(year), "u1", Money::cents(500_050))
            .set_on::<unemployment_forms::FederalWithheld>(
            "unemployment_forms/u1",
            Money::dollars(500),
        );
        assert_eq!(paid.eval::<Unemployment>(), Ok(Money::dollars(5_001)));
        assert_eq!(paid.eval::<WithheldOn1099s>(), Ok(Money::dollars(500)));
        assert_eq!(paid.eval::<needs::Schedule1>(), Ok(true));
        assert_eq!(
            paid.eval::<Agi>().unwrap() - usual.eval::<Agi>().unwrap(),
            Money::dollars(5_001)
        );
        let paid = || with_unemployment(worker(year), "u1", Money::dollars(5_000));
        let about = "unemployment_forms/u1";
        for unusual in [
            paid().set_on::<unemployment_forms::Adjusted>(about, true),
            paid().set_on::<unemployment_forms::Special>(about, true),
        ] {
            assert_eq!(
                unusual.blocked::<Refund>(),
                ["unsupported us.unhandled.unusual_unemployment of return/r1"]
            );
        }
    }
}

#[test]
fn a_penalty_for_early_withdrawal_lowers_agi_but_not_interest() {
    for year in YEARS {
        let before = with_interest(worker(year), "i2", Money::dollars(400), Money::ZERO);
        let after = with_interest(worker(year), "i2", Money::dollars(400), Money::ZERO)
            .set_on::<interest_forms::EarlyWithdrawalPenalty>(
            "interest_forms/i2",
            Money::cents(12_050),
        );
        let penalty = Money::dollars(121);
        let both = |scenario: &Scenario| {
            [
                scenario.eval::<Agi>().unwrap(),
                scenario.eval::<IncomeForBenefits>().unwrap(),
                scenario.eval::<NetInvestmentIncome>().unwrap(),
            ]
        };
        assert_eq!(after.eval::<EarlyWithdrawalPenalty>(), Ok(penalty));
        assert_eq!(after.eval::<InvestmentDeductions>(), Ok(penalty));
        assert_eq!(both(&after), both(&before).map(|amount| amount - penalty));
        assert_eq!(after.eval::<TaxableInterest>(), Ok(Money::dollars(520)));
        assert_eq!(after.eval::<needs::Schedule1>(), Ok(true));
    }
}

#[test]
fn student_loan_interest_up_to_the_limit() {
    for year in YEARS {
        for (cents, counted) in [(249_949, 2_499), (250_000, 2_500), (250_100, 2_500)] {
            let loan = borrower(year, 70_000, Money::cents(cents));
            assert_eq!(
                loan.eval::<StudentLoanDeduction>(),
                Ok(Money::dollars(counted))
            );
            assert_eq!(loan.eval::<Agi>(), Ok(Money::dollars(70_000 - counted)));
        }
    }
}

#[test]
fn student_loan_interest_and_income() {
    // Income, and what is left of 2,500. The share lost has three decimal places.
    for (year, start) in [(2023, 75_000), (2024, 80_000), (2025, 85_000)] {
        for (over, left) in [
            (-1, 2_500),
            (0, 2_500),
            (1, 2_500),
            (3_000, 2_000),
            (7_500, 1_250),
            (14_999, 0),
            (15_000, 0),
            (15_001, 0),
        ] {
            let loan = borrower(year, start + over, Money::dollars(2_500));
            assert_eq!(
                loan.eval::<StudentLoanDeduction>(),
                Ok(Money::dollars(left)),
                "{year}, {over} over"
            );
        }
    }
}

#[test]
fn a_couple_has_higher_limits() {
    for (year, start) in [(2023, 155_000), (2024, 165_000), (2025, 170_000)] {
        for (over, left) in [
            (-1, 1_000),
            (0, 1_000),
            // 1 / 30,000 is 0.000, and 29,999 / 30,000 is 1.000.
            (1, 1_000),
            (15_000, 500),
            (29_999, 0),
            (30_000, 0),
            (30_001, 0),
        ] {
            let loan = married(borrower(year, start + over, Money::dollars(1_000)));
            assert_eq!(
                loan.eval::<StudentLoanDeduction>(),
                Ok(Money::dollars(left))
            );
        }
    }
}

#[test]
fn loans_that_may_not_count() {
    let loan = || borrower(2025, 70_000, Money::dollars(100));
    for unusual in [
        loan().set_on::<student_loans::Limited>("student_loans/s1", true),
        loan().set_on::<student_loans::PaidByOthers>("student_loans/s1", true),
    ] {
        assert_eq!(
            unusual.blocked::<Refund>(),
            ["unsupported us.unhandled.limited_student_loan of return/r1"]
        );
    }
}

#[test]
fn people_who_cannot_deduct_student_loan_interest() {
    let loan = || borrower(2025, 70_000, Money::dollars(100));
    assert!(loan().blocked::<Refund>().is_empty());
    let apart = loan().set::<FilingStatus>(FilingStatus::MarriedSeparate);
    assert!(apart.eval::<StudentLoanDeduction>().is_err());
    // Only someone who could be claimed is asked if they are.
    let claimed = loan().set::<person::CanBeClaimed>(true);
    assert_eq!(
        claimed.blocked::<Refund>(),
        ["facts.is_claimed of return/r1"]
    );
    let is = |yes| {
        claimed
            .clone()
            .set::<crate::facts::IsClaimed>(yes)
            .eval::<StudentLoanDeduction>()
    };
    assert_eq!(is(true), Ok(Money::ZERO));
    assert_eq!(is(false), Ok(Money::dollars(100)));
    // It doesn't matter for them that we couldn't handle the loan.
    let limited = claimed
        .set_on::<student_loans::Limited>("student_loans/s1", true)
        .set::<crate::facts::IsClaimed>(true);
    assert_eq!(limited.eval::<StudentLoanDeduction>(), Ok(Money::ZERO));
    assert_eq!(limited.blocked::<Refund>(), Vec::<String>::new());
}

#[test]
fn what_is_missing_is_asked_for() {
    let loan = worker(2025)
        .add("student_loans/s1")
        .set_on::<student_loans::Owner>("student_loans/s1", EntityId::new("p1").unwrap());
    let asked = loan.blocked::<StudentLoanDeduction>();
    for question in ["limited", "paid_by_others"] {
        let question = format!("facts.student_loans.{question} of student_loans/s1");
        assert!(asked.contains(&question), "{question}: {asked:?}");
    }
    assert!(loan.eval::<StandardDeduction>().is_ok());
    let usual = loan
        .set_on::<student_loans::Limited>("student_loans/s1", false)
        .set_on::<student_loans::PaidByOthers>("student_loans/s1", false);
    assert_eq!(
        usual.blocked::<StudentLoanDeduction>(),
        ["facts.student_loans.interest of student_loans/s1"]
    );

    let paid = worker(2025)
        .add("unemployment_forms/u1")
        .set_on::<unemployment_forms::Owner>("unemployment_forms/u1", EntityId::new("p1").unwrap());
    let asked = paid.blocked::<Unemployment>();
    for question in ["adjusted", "special"] {
        let question = format!("facts.unemployment_forms.{question} of unemployment_forms/u1");
        assert!(asked.contains(&question), "{question}: {asked:?}");
    }
    let usual = paid
        .set_on::<unemployment_forms::Adjusted>("unemployment_forms/u1", false)
        .set_on::<unemployment_forms::Special>("unemployment_forms/u1", false);
    assert_eq!(
        usual.blocked::<Unemployment>(),
        ["facts.unemployment_forms.compensation of unemployment_forms/u1"]
    );
}

#[test]
fn state_tax_on_unemployment_can_be_itemized() {
    let about = "unemployment_forms/u1";
    let paid = with_unemployment(worker(2025), "u1", Money::dollars(5_000))
        .set_on::<unemployment_forms::State>(about, State::NY);
    let before = paid.eval::<StateIncomeTaxPaid>().unwrap();
    let paid = paid.set_on::<unemployment_forms::StateWithheld>(about, Money::dollars(125));
    let after = paid.eval::<StateIncomeTaxPaid>().unwrap();
    assert_eq!(after - before, Money::dollars(125));
}
