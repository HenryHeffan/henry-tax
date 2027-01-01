//! Schedule 1-A: the deductions for tips, overtime pay and car loan interest, which started in 2025.
//! The one for people who are 65 or older is in `deductions`.
//!
//! The income here is AGI, because the return stops for income earned abroad.

use super::numbers::{
    CarLoanDeductionMost, CarLoanDeductionPhaseOutStart, CarLoanDeductionPhaseOutStep,
    OvertimeDeductionMost, OvertimeDeductionPhaseOutStart, OvertimeDeductionPhaseOutStep,
    TipsDeductionMost, TipsDeductionPhaseOutStart, TipsDeductionPhaseOutStep,
};
use super::unhandled::BusinessTips;
use super::{
    Agi, CarLoanDeduction, CarLoanDeductionExcess, CarLoanDeductionLimit,
    CarLoanDeductionReduction, CarLoanDeductionSteps, CarLoanInterest, FullCarLoanDeduction,
    FullOvertimeDeduction, FullTipsDeduction, OvertimeDeduction, OvertimeDeductionExcess,
    OvertimeDeductionLimit, OvertimeDeductionReduction, OvertimeDeductionSteps, QualifiedOvertime,
    QualifiedTips, TemporaryDeductions, TipsDeduction, TipsDeductionExcess, TipsDeductionLimit,
    TipsDeductionReduction, TipsDeductionSteps, TipsFromOneEmployer, car_loan, person, w2,
};
use crate::engine::{
    Eval, Fact, In, List, Money, Param, Person, Rate, Return, RoundTo, Rounding, Rule, join,
    read_all, rule,
};
use crate::facts::person::SsnValidForWork;
use crate::facts::{
    CarLoans, FilingStatus, HadOvertime, HadTips, PaidCarLoanInterest, W2s, car_loans, w2s,
};

const THOUSAND: Money = Money::dollars(1_000);

/// How far AGI is over the limit. Nobody fills in this part of the form without something to deduct.
fn excess<Full: Fact<Value = Money>, Limit: Fact<Value = Money>>(
    full: In<Full>,
    agi: In<Agi>,
    limit: In<Limit>,
) -> Eval<Money> {
    if full.get()? == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let (agi, limit) = read_all!(agi, limit)?;
    Ok((agi - limit).max(Money::ZERO))
}

/// How many thousands of dollars there are, as a whole number.
fn thousands(amount: Money, rounding: Rounding) -> Rate {
    Rate::ratio(amount, THOUSAND, 0, rounding).unwrap_or(Rate::ZERO)
}

// Nobody is asked about their number unless they have some.
#[rule(
    fact = person::QualifiedTips,
    scope = Person,
    years = 2025..,
    cite = "Instructions for Schedule 1-A (2025), Part II, Valid SSN for No Tax on Tips",
)]
fn person_qualified_tips(
    had: In<HadTips>,
    forms: List<W2s, w2s::QualifiedTips>,
    ssn: In<SsnValidForWork>,
) -> Eval<Money> {
    if !had.get()? {
        return Ok(Money::ZERO);
    }
    let tips = forms.sum(w2s::QualifiedTips)?;
    if tips == Money::ZERO || !ssn.get()? {
        return Ok(Money::ZERO);
    }
    Ok(tips)
}

#[rule(
    fact = person::QualifiedOvertime,
    scope = Person,
    years = 2025..,
    cite = "Instructions for Schedule 1-A (2025), Part III, Valid SSN",
)]
fn person_qualified_overtime(
    had: In<HadOvertime>,
    forms: List<W2s, w2s::QualifiedOvertime>,
    ssn: In<SsnValidForWork>,
) -> Eval<Money> {
    if !had.get()? {
        return Ok(Money::ZERO);
    }
    let overtime = forms.sum(w2s::QualifiedOvertime)?;
    if overtime == Money::ZERO || !ssn.get()? {
        return Ok(Money::ZERO);
    }
    Ok(overtime)
}

// Tips that an employer didn't hear about (line 4b) and tips from someone's own business (line 5) stop
// the return.
#[rule(
    fact = QualifiedTips,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), lines 4c and 6",
)]
fn qualified_tips(
    people: List<Person, person::QualifiedTips>,
    in_business: In<BusinessTips>,
) -> Eval<Money> {
    let (total, _) = join(people.sum(person::QualifiedTips), in_business.get())?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

// With more than one employer, the line says 0 and only the next one has the total.
#[rule(
    fact = TipsFromOneEmployer,
    scope = Return,
    years = 2025..,
    cite = "Instructions for Schedule 1-A (2025), lines 4a and 4c",
)]
fn tips_from_one_employer(
    tips: In<QualifiedTips>,
    forms: List<W2s, (w2::Employer, w2s::QualifiedTips)>,
) -> Eval<Money> {
    let tips = tips.get()?;
    if tips == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let by_employer = forms.by(w2::Employer).sum(w2s::QualifiedTips)?;
    let employers = by_employer
        .into_values()
        .filter(|tips| *tips != Money::ZERO);
    Ok(if employers.count() == 1 {
        tips
    } else {
        Money::ZERO
    })
}

// Pay for overtime that isn't on a W-2 (line 14b) stops the return.
#[rule(
    fact = QualifiedOvertime,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), lines 14a and 14c",
)]
fn qualified_overtime(people: List<Person, person::QualifiedOvertime>) -> Eval<Money> {
    let total = people.sum(person::QualifiedOvertime)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = car_loan::Interest,
    scope = CarLoans,
    years = 2025..,
    cite = "Instructions for Schedule 1-A (2025), Part IV, Qualified passenger vehicle loan interest",
)]
fn car_loan_interest_on_one(
    qualifies: In<car_loans::Qualifies>,
    interest: In<car_loans::Interest>,
) -> Eval<Money> {
    if !qualifies.get()? {
        return Ok(Money::ZERO);
    }
    interest.get()
}

#[rule(
    fact = car_loan::Listed,
    scope = CarLoans,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 22, column (iii)",
)]
fn car_loan_interest_listed(interest: In<car_loan::Interest>) -> Eval<Money> {
    Ok(interest.get()?.round(RoundTo::Dollar, Rounding::HalfUp))
}

// The cents are added up first, as on Schedule B.
#[rule(
    fact = CarLoanInterest,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 23",
)]
fn car_loan_interest(
    paid: In<PaidCarLoanInterest>,
    loans: List<CarLoans, car_loan::Interest>,
) -> Eval<Money> {
    if !paid.get()? {
        return Ok(Money::ZERO);
    }
    let total = loans.sum(car_loan::Interest)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = FullTipsDeduction,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 7",
)]
fn full_tips_deduction(most: Param<TipsDeductionMost>, tips: In<QualifiedTips>) -> Eval<Money> {
    let (most, tips) = read_all!(most, tips)?;
    Ok(tips.min(most))
}

#[rule(
    fact = TipsDeductionLimit,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 9",
)]
fn tips_deduction_limit(
    start: Param<TipsDeductionPhaseOutStart>,
    status: In<FilingStatus>,
) -> Eval<Money> {
    let (start, status) = read_all!(start, status)?;
    Ok(start(status))
}

#[rule(
    fact = TipsDeductionExcess,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), lines 8 to 10",
)]
fn tips_deduction_excess(
    full: In<FullTipsDeduction>,
    agi: In<Agi>,
    limit: In<TipsDeductionLimit>,
) -> Eval<Money> {
    excess(full, agi, limit)
}

#[rule(
    fact = TipsDeductionSteps,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 11",
)]
fn tips_deduction_steps(excess: In<TipsDeductionExcess>) -> Eval<Rate> {
    Ok(thousands(excess.get()?, Rounding::Down))
}

#[rule(
    fact = TipsDeductionReduction,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 12",
)]
fn tips_deduction_reduction(
    step: Param<TipsDeductionPhaseOutStep>,
    steps: In<TipsDeductionSteps>,
) -> Eval<Money> {
    let (step, steps) = read_all!(step, steps)?;
    Ok((step * steps).round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = TipsDeduction,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 13",
)]
fn tips_deduction(full: In<FullTipsDeduction>, less: In<TipsDeductionReduction>) -> Eval<Money> {
    let (full, less) = read_all!(full, less)?;
    Ok((full - less).max(Money::ZERO))
}

#[rule(
    fact = FullOvertimeDeduction,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 15",
)]
fn full_overtime_deduction(
    most: Param<OvertimeDeductionMost>,
    status: In<FilingStatus>,
    overtime: In<QualifiedOvertime>,
) -> Eval<Money> {
    let (most, status, overtime) = read_all!(most, status, overtime)?;
    Ok(overtime.min(most(status)))
}

#[rule(
    fact = OvertimeDeductionLimit,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 17",
)]
fn overtime_deduction_limit(
    start: Param<OvertimeDeductionPhaseOutStart>,
    status: In<FilingStatus>,
) -> Eval<Money> {
    let (start, status) = read_all!(start, status)?;
    Ok(start(status))
}

#[rule(
    fact = OvertimeDeductionExcess,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), lines 16 to 18",
)]
fn overtime_deduction_excess(
    full: In<FullOvertimeDeduction>,
    agi: In<Agi>,
    limit: In<OvertimeDeductionLimit>,
) -> Eval<Money> {
    excess(full, agi, limit)
}

#[rule(
    fact = OvertimeDeductionSteps,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 19",
)]
fn overtime_deduction_steps(excess: In<OvertimeDeductionExcess>) -> Eval<Rate> {
    Ok(thousands(excess.get()?, Rounding::Down))
}

#[rule(
    fact = OvertimeDeductionReduction,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 20",
)]
fn overtime_deduction_reduction(
    step: Param<OvertimeDeductionPhaseOutStep>,
    steps: In<OvertimeDeductionSteps>,
) -> Eval<Money> {
    let (step, steps) = read_all!(step, steps)?;
    Ok((step * steps).round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = OvertimeDeduction,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 21",
)]
fn overtime_deduction(
    full: In<FullOvertimeDeduction>,
    less: In<OvertimeDeductionReduction>,
) -> Eval<Money> {
    let (full, less) = read_all!(full, less)?;
    Ok((full - less).max(Money::ZERO))
}

#[rule(
    fact = FullCarLoanDeduction,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 24",
)]
fn full_car_loan_deduction(
    most: Param<CarLoanDeductionMost>,
    interest: In<CarLoanInterest>,
) -> Eval<Money> {
    let (most, interest) = read_all!(most, interest)?;
    Ok(interest.min(most))
}

#[rule(
    fact = CarLoanDeductionLimit,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 26",
)]
fn car_loan_deduction_limit(
    start: Param<CarLoanDeductionPhaseOutStart>,
    status: In<FilingStatus>,
) -> Eval<Money> {
    let (start, status) = read_all!(start, status)?;
    Ok(start(status))
}

#[rule(
    fact = CarLoanDeductionExcess,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), lines 25 to 27",
)]
fn car_loan_deduction_excess(
    full: In<FullCarLoanDeduction>,
    agi: In<Agi>,
    limit: In<CarLoanDeductionLimit>,
) -> Eval<Money> {
    excess(full, agi, limit)
}

#[rule(
    fact = CarLoanDeductionSteps,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 28",
)]
fn car_loan_deduction_steps(excess: In<CarLoanDeductionExcess>) -> Eval<Rate> {
    Ok(thousands(excess.get()?, Rounding::Up))
}

#[rule(
    fact = CarLoanDeductionReduction,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 29",
)]
fn car_loan_deduction_reduction(
    step: Param<CarLoanDeductionPhaseOutStep>,
    steps: In<CarLoanDeductionSteps>,
) -> Eval<Money> {
    let (step, steps) = read_all!(step, steps)?;
    Ok((step * steps).round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = CarLoanDeduction,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), line 30",
)]
fn car_loan_deduction(
    full: In<FullCarLoanDeduction>,
    less: In<CarLoanDeductionReduction>,
) -> Eval<Money> {
    let (full, less) = read_all!(full, less)?;
    Ok((full - less).max(Money::ZERO))
}

#[rule(
    fact = TemporaryDeductions,
    scope = Return,
    years = 2025..,
    cite = "Form 1040, Schedule 1-A (2025), lines 13, 21 and 30",
)]
fn temporary_deductions(
    tips: In<TipsDeduction>,
    overtime: In<OvertimeDeduction>,
    interest: In<CarLoanDeduction>,
) -> Eval<Money> {
    let (tips, overtime, interest) = read_all!(tips, overtime, interest)?;
    Ok(tips + overtime + interest)
}

pub const RULES: &[Rule] = &[
    PERSON_QUALIFIED_TIPS,
    PERSON_QUALIFIED_OVERTIME,
    QUALIFIED_TIPS,
    TIPS_FROM_ONE_EMPLOYER,
    QUALIFIED_OVERTIME,
    CAR_LOAN_INTEREST_ON_ONE,
    CAR_LOAN_INTEREST_LISTED,
    CAR_LOAN_INTEREST,
    FULL_TIPS_DEDUCTION,
    TIPS_DEDUCTION_LIMIT,
    TIPS_DEDUCTION_EXCESS,
    TIPS_DEDUCTION_STEPS,
    TIPS_DEDUCTION_REDUCTION,
    TIPS_DEDUCTION,
    FULL_OVERTIME_DEDUCTION,
    OVERTIME_DEDUCTION_LIMIT,
    OVERTIME_DEDUCTION_EXCESS,
    OVERTIME_DEDUCTION_STEPS,
    OVERTIME_DEDUCTION_REDUCTION,
    OVERTIME_DEDUCTION,
    FULL_CAR_LOAN_DEDUCTION,
    CAR_LOAN_DEDUCTION_LIMIT,
    CAR_LOAN_DEDUCTION_EXCESS,
    CAR_LOAN_DEDUCTION_STEPS,
    CAR_LOAN_DEDUCTION_REDUCTION,
    CAR_LOAN_DEDUCTION,
    TEMPORARY_DEDUCTIONS,
];

#[cfg(test)]
mod tests;
