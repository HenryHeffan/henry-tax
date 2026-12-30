//! Tests for Schedule 1.

use super::*;
use crate::scenario::Scenario;
use crate::us::tests::{married, with_interest, with_student_loan, with_unemployment, worker};
use crate::us::{Agi, Refund, StandardDeduction, WithheldOn1099s, needs};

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
        let adjusted = paid.set_on::<unemployment_forms::Adjusted>("unemployment_forms/u1", true);
        assert_eq!(
            adjusted.blocked::<Refund>(),
            ["unsupported us.unhandled.unusual_unemployment of return/r1"]
        );
    }
}

#[test]
fn a_penalty_for_early_withdrawal_lowers_agi_but_not_interest() {
    let saver = with_interest(worker(2025), "i2", Money::dollars(400), Money::ZERO);
    let before = saver.eval::<Agi>().unwrap();
    let saver = saver.set_on::<interest_forms::EarlyWithdrawalPenalty>(
        "interest_forms/i2",
        Money::cents(12_050),
    );
    assert_eq!(
        saver.eval::<EarlyWithdrawalPenalty>(),
        Ok(Money::dollars(121))
    );
    assert_eq!(saver.eval::<Agi>().unwrap(), before - Money::dollars(121));
    assert_eq!(saver.eval::<needs::Schedule1>(), Ok(true));
}

#[test]
fn student_loan_interest_up_to_the_limit() {
    for (cents, counted) in [(249_949, 2_499), (250_000, 2_500), (250_100, 2_500)] {
        let loan = borrower(2025, 70_000, Money::cents(cents));
        assert_eq!(
            loan.eval::<StudentLoanDeduction>(),
            Ok(Money::dollars(counted))
        );
        assert_eq!(loan.eval::<Agi>(), Ok(Money::dollars(70_000 - counted)));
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
        for (over, left) in [(0, 1_000), (15_000, 500), (30_000, 0)] {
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
    let loan = borrower(2025, 70_000, Money::dollars(100))
        .set_on::<student_loans::Limited>("student_loans/s1", true);
    assert_eq!(
        loan.blocked::<Refund>(),
        ["unsupported us.unhandled.limited_student_loan of return/r1"]
    );
    let missing = worker(2025).add("student_loans/s1");
    assert!(missing.eval::<StudentLoanDeduction>().is_err());
    assert!(missing.eval::<StandardDeduction>().is_ok());
}
