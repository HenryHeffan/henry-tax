//! Schedule 1: unemployment compensation, and the adjustments to income that we can handle.

use super::HalfSelfEmploymentTax;
use super::numbers::{StudentLoanLimit, StudentLoanStart, StudentLoanStep};
use super::unhandled::{
    ExcessHsa, LimitedStudentLoan, NondeductibleIraAndPayment, OtherStatus, SpecialInterest,
    UnusualUnemployment,
};
use super::{
    Adjustments, EarlyWithdrawalPenalty, HsaDeduction, IraDeduction, IsClaimed,
    StudentLoanDeduction, StudentLoanInterest, TotalAdjustments, TotalIncome, Unemployment, found,
};
use crate::engine::join;
use crate::engine::{
    Eval, In, List, Money, Param, Rate, Return, RoundTo, Rounding, Rule, any_known, read_all, rule,
};
use crate::facts::{
    FilingStatus, InterestForms, StudentLoans, UnemploymentForms, interest_forms, student_loans,
    unemployment_forms,
};

#[rule(
    fact = found::UnusualUnemployment,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 1, line 7",
)]
fn unusual_unemployment(
    adjusted: List<UnemploymentForms, unemployment_forms::Adjusted>,
    special: List<UnemploymentForms, unemployment_forms::Special>,
) -> Eval<bool> {
    any_known([
        adjusted.any(unemployment_forms::Adjusted, |yes| yes),
        special.any(unemployment_forms::Special, |yes| yes),
    ])
}

#[rule(
    fact = Unemployment,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 1, line 7",
)]
fn unemployment(
    forms: List<UnemploymentForms, unemployment_forms::Compensation>,
    unusual: In<UnusualUnemployment>,
) -> Eval<Money> {
    unusual.get()?;
    let total = forms.sum(unemployment_forms::Compensation)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = EarlyWithdrawalPenalty,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 1, line 18",
)]
fn early_withdrawal_penalty(
    forms: List<InterestForms, interest_forms::EarlyWithdrawalPenalty>,
    special: In<SpecialInterest>,
) -> Eval<Money> {
    special.get()?;
    let total = forms.sum(interest_forms::EarlyWithdrawalPenalty)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = found::LimitedStudentLoan,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 1, line 21, \"Qualified student loan\"; \
            Publication 970, chapter 4, \"No Double Benefit Allowed\"",
)]
fn limited_student_loan(
    limited: List<StudentLoans, student_loans::Limited>,
    paid_by_others: List<StudentLoans, student_loans::PaidByOthers>,
) -> Eval<bool> {
    any_known([
        limited.any(student_loans::Limited, |yes| yes),
        paid_by_others.any(student_loans::PaidByOthers, |yes| yes),
    ])
}

#[rule(
    fact = StudentLoanInterest,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, \"Student Loan Interest Deduction Worksheet\", line 1",
)]
fn student_loan_interest(
    limit: Param<StudentLoanLimit>,
    loans: List<StudentLoans, student_loans::Interest>,
    limited: In<LimitedStudentLoan>,
) -> Eval<Money> {
    let (limit, _) = read_all!(limit, limited)?;
    let total = loans.sum(student_loans::Interest)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp).min(limit))
}

// Nobody who files separately can take it, which stops the return.
#[rule(
    fact = StudentLoanDeduction,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, \"Student Loan Interest Deduction\" and its worksheet, lines 2 to 9",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each number on the worksheet"
)]
fn student_loan_deduction(
    start: Param<StudentLoanStart>,
    step: Param<StudentLoanStep>,
    status: In<FilingStatus>,
    other_status: In<OtherStatus>,
    claimed: In<IsClaimed>,
    loans: List<StudentLoans, student_loans::Interest>,
    interest: In<StudentLoanInterest>,
    income: In<TotalIncome>,
    adjustments: In<Adjustments>,
    penalty: In<EarlyWithdrawalPenalty>,
    hsa: In<HsaDeduction>,
    ira: In<IraDeduction>,
    half: In<HalfSelfEmploymentTax>,
) -> Eval<Money> {
    // Someone who is claimed has no deduction, even for a loan that we can't handle.
    if loans.count()? == 0 || claimed.get()? {
        return Ok(Money::ZERO);
    }
    let interest = interest.get()?;
    if interest == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let ((start, step, status, _, income), (adjustments, penalty, hsa, ira, half)) = join(
        read_all!(start, step, status, other_status, income),
        read_all!(adjustments, penalty, hsa, ira, half),
    )?;
    let over = (income - adjustments - penalty - hsa - ira - half - start(status)).max(Money::ZERO);
    let step = step(status);
    if over >= step {
        return Ok(Money::ZERO);
    }
    let lost = Rate::ratio(over, step, 3, Rounding::HalfUp).map_or(interest, |share| {
        (interest * share).round(RoundTo::Dollar, Rounding::HalfUp)
    });
    Ok(interest - lost)
}

#[rule(
    fact = TotalAdjustments,
    scope = Return,
    years = 2023..,
    cite = "Schedule 1 (Form 1040), line 26",
)]
#[expect(clippy::too_many_arguments, reason = "one for each line that is added")]
fn total_adjustments(
    others: In<Adjustments>,
    penalty: In<EarlyWithdrawalPenalty>,
    hsa: In<HsaDeduction>,
    excess_hsa: In<ExcessHsa>,
    ira: In<IraDeduction>,
    ira_and_payment: In<NondeductibleIraAndPayment>,
    student_loans: In<StudentLoanDeduction>,
    half: In<HalfSelfEmploymentTax>,
) -> Eval<Money> {
    let ((others, penalty, hsa, _), (ira, _, student_loans, half)) = join(
        read_all!(others, penalty, hsa, excess_hsa),
        read_all!(ira, ira_and_payment, student_loans, half),
    )?;
    Ok(others + penalty + hsa + ira + student_loans + half)
}

pub const RULES: &[Rule] = &[
    UNUSUAL_UNEMPLOYMENT,
    UNEMPLOYMENT,
    EARLY_WITHDRAWAL_PENALTY,
    LIMITED_STUDENT_LOAN,
    STUDENT_LOAN_INTEREST,
    STUDENT_LOAN_DEDUCTION,
    TOTAL_ADJUSTMENTS,
];

#[cfg(test)]
mod tests;
