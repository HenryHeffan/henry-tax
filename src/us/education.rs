//! The two credits for the costs of college and other study: the American opportunity credit and the
//! lifetime learning credit.

use std::num::NonZeroU32;

use super::numbers::{
    EducationCreditLimit, EducationCreditRange, FirstBirthYearUnder19, FirstBirthYearUnder24,
    LifetimeCreditCostsMost, LifetimeCreditRate, OpportunityCreditCostsMost,
    OpportunityCreditFullCosts, OpportunityCreditRate, OpportunityCreditRefundableRate,
};
use super::{
    Agi, CareCredit, EducationCreditIncomeLimit, EducationCreditIncomeRange, EducationCreditRate,
    EducationCreditRoom, EducationCredits, ForeignTaxCredit, IsClaimed, LifetimeCosts,
    LifetimeCostsThatCount, LifetimeCredit, LifetimeCreditBeforeIncome,
    LosesRefundableEducationCredit, NonrefundableOpportunityCredit, OpportunityCredit,
    OpportunityCreditBeforeIncome, RefundableOpportunityCredit, TaxBeforeCredits,
    TaxForEducationCredits, found, needs, student, unhandled,
};
use crate::engine::{
    Eval, In, List, Money, Param, Person, Rate, Return, RoundTo, Rounding, Rule, any_known, join,
    read_all, rule,
};
use crate::facts::person::BirthDate;
use crate::facts::{
    FilingStatus, HasUnusualEducation, ListsStudentTwice, LittleOwnSupport, PaidForCollege,
    Students, students,
};

const DOLLAR: RoundTo = RoundTo::Dollars(NonZeroU32::MIN);

// Each question on the form is only for a student who passed the one before.
#[rule(
    fact = student::HasOpportunityYearsLeft,
    scope = Students,
    years = 2023..,
    cite = "Form 8863, line 23",
)]
fn has_opportunity_years_left(claimed: In<students::ClaimedFourTimes>) -> Eval<bool> {
    Ok(!claimed.get()?)
}

#[rule(
    fact = student::StudiesForDegree,
    scope = Students,
    years = 2023..,
    cite = "Form 8863, line 24",
)]
fn studies_for_degree(
    before: In<student::HasOpportunityYearsLeft>,
    half_time: In<students::HalfTimeForDegree>,
) -> Eval<bool> {
    Ok(before.get()? && half_time.get()?)
}

#[rule(
    fact = student::InFirstFourYears,
    scope = Students,
    years = 2023..,
    cite = "Form 8863, line 25",
)]
fn in_first_four_years(
    before: In<student::StudiesForDegree>,
    finished: In<students::FinishedFourYears>,
) -> Eval<bool> {
    Ok(before.get()? && !finished.get()?)
}

#[rule(
    fact = student::CanHaveOpportunityCredit,
    scope = Students,
    years = 2023..,
    cite = "Form 8863, line 26",
)]
fn can_have_opportunity_credit(
    before: In<student::InFirstFourYears>,
    felony: In<students::DrugFelony>,
) -> Eval<bool> {
    Ok(before.get()? && !felony.get()?)
}

// Cents are added first, and only the total is rounded.
#[rule(
    fact = student::OpportunityCosts,
    scope = Students,
    years = 2023..,
    cite = "Form 8863, line 27; Instructions for Form 8863, Adjusted Qualified Education Expenses Worksheet",
)]
fn opportunity_costs(
    most: Param<OpportunityCreditCostsMost>,
    can: In<student::CanHaveOpportunityCredit>,
    tuition: In<students::Tuition>,
    books: In<students::Books>,
    help: In<students::Help>,
) -> Eval<Money> {
    if !can.get()? {
        return Ok(Money::ZERO);
    }
    let (most, tuition, books, help) = read_all!(most, tuition, books, help)?;
    let costs = (tuition + books - help).max(Money::ZERO);
    Ok(costs.round(DOLLAR, Rounding::HalfUp).min(most))
}

#[rule(
    fact = student::OpportunityCostsOverFull,
    scope = Students,
    years = 2023..,
    cite = "Form 8863, line 28",
)]
fn opportunity_costs_over_full(
    full: Param<OpportunityCreditFullCosts>,
    costs: In<student::OpportunityCosts>,
) -> Eval<Money> {
    let (full, costs) = read_all!(full, costs)?;
    Ok((costs - full).max(Money::ZERO))
}

#[rule(
    fact = student::OpportunityCreditOverFull,
    scope = Students,
    years = 2023..,
    cite = "Form 8863, line 29",
)]
fn opportunity_credit_over_full(
    rate: Param<OpportunityCreditRate>,
    over: In<student::OpportunityCostsOverFull>,
) -> Eval<Money> {
    let (rate, over) = read_all!(rate, over)?;
    Ok((over * rate).round(DOLLAR, Rounding::HalfUp))
}

#[rule(
    fact = student::OpportunityCredit,
    scope = Students,
    years = 2023..,
    cite = "Form 8863, line 30",
)]
fn students_opportunity_credit(
    costs: In<student::OpportunityCosts>,
    over: In<student::OpportunityCostsOverFull>,
    credit: In<student::OpportunityCreditOverFull>,
) -> Eval<Money> {
    let (costs, over, credit) = read_all!(costs, over, credit)?;
    Ok(costs - over + credit)
}

// Books only count if they had to be bought from the school, which makes them part of the fees.
#[rule(
    fact = student::LifetimeCosts,
    scope = Students,
    years = 2023..,
    cite = "Form 8863, line 31; Instructions for Form 8863, Qualified Education Expenses and \
            Adjusted Qualified Education Expenses Worksheet",
)]
fn students_lifetime_costs(
    can: In<student::CanHaveOpportunityCredit>,
    tuition: In<students::Tuition>,
    help: In<students::Help>,
) -> Eval<Money> {
    if can.get()? {
        return Ok(Money::ZERO);
    }
    let (tuition, help) = read_all!(tuition, help)?;
    let costs = (tuition - help).max(Money::ZERO);
    Ok(costs.round(DOLLAR, Rounding::HalfUp))
}

#[rule(
    fact = EducationCreditIncomeLimit,
    scope = Return,
    years = 2023..,
    cite = "Form 8863, lines 2 and 13",
)]
fn education_credit_income_limit(
    limit: Param<EducationCreditLimit>,
    status: In<FilingStatus>,
) -> Eval<Money> {
    let (limit, status) = read_all!(limit, status)?;
    Ok(limit(status))
}

#[rule(
    fact = EducationCreditRoom,
    scope = Return,
    years = 2023..,
    cite = "Form 8863, lines 4 and 15",
)]
fn education_credit_room(limit: In<EducationCreditIncomeLimit>, agi: In<Agi>) -> Eval<Money> {
    let (limit, agi) = read_all!(limit, agi)?;
    Ok((limit - agi).max(Money::ZERO))
}

#[rule(
    fact = EducationCreditIncomeRange,
    scope = Return,
    years = 2023..,
    cite = "Form 8863, lines 5 and 16",
)]
fn education_credit_income_range(
    range: Param<EducationCreditRange>,
    status: In<FilingStatus>,
) -> Eval<Money> {
    let (range, status) = read_all!(range, status)?;
    Ok(range(status))
}

// It is zero for anyone who can't have a credit. Just below the limit it can round to zero too.
#[rule(
    fact = EducationCreditRate,
    scope = Return,
    years = 2023..,
    cite = "Form 8863, lines 6 and 17",
)]
fn education_credit_rate(
    paid: In<PaidForCollege>,
    room: In<EducationCreditRoom>,
    range: In<EducationCreditIncomeRange>,
) -> Eval<Rate> {
    if !paid.get()? {
        return Ok(Rate::ZERO);
    }
    let (room, range) = read_all!(room, range)?;
    Ok(Rate::ratio(room.min(range), range, 3, Rounding::HalfUp).unwrap_or(Rate::ZERO))
}

#[rule(
    fact = found::UnusualEducation,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8863, Who Cannot Claim a Credit, Form 1098-T requirement, Form 8862 may \
            be required, Credit recapture, and lines 7 and 22",
)]
fn unusual_education(
    paid: In<PaidForCollege>,
    room: In<EducationCreditRoom>,
    claimed: In<IsClaimed>,
    unusual: In<HasUnusualEducation>,
    students: List<Students, students::Unusual>,
    all: List<Students, students::Unusual>,
    twice: In<ListsStudentTwice>,
) -> Eval<bool> {
    if !paid.get()? || room.get()? == Money::ZERO || claimed.get()? {
        return Ok(false);
    }
    any_known([
        unusual.get(),
        students.any(students::Unusual, |yes| yes),
        all.count().and_then(|count| Ok(count > 1 && twice.get()?)),
    ])
}

#[rule(
    fact = OpportunityCreditBeforeIncome,
    scope = Return,
    years = 2023..,
    cite = "Form 8863, line 1",
)]
fn opportunity_credit_before_income(
    paid: In<PaidForCollege>,
    room: In<EducationCreditRoom>,
    claimed: In<IsClaimed>,
    unusual: In<unhandled::UnusualEducation>,
    students: List<Students, student::OpportunityCredit>,
) -> Eval<Money> {
    if !paid.get()? || room.get()? == Money::ZERO || claimed.get()? {
        return Ok(Money::ZERO);
    }
    let (total, _) = join(students.sum(student::OpportunityCredit), unusual.get())?;
    Ok(total)
}

#[rule(
    fact = OpportunityCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 8863, line 7",
)]
fn opportunity_credit(
    credit: In<OpportunityCreditBeforeIncome>,
    rate: In<EducationCreditRate>,
) -> Eval<Money> {
    let (credit, rate) = read_all!(credit, rate)?;
    Ok((credit * rate).round(DOLLAR, Rounding::HalfUp))
}

// Someone who files alone. Their birthday only shows who is young enough to be asked.
#[rule(
    fact = LosesRefundableEducationCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 8863, line 7; Instructions for Form 8863, line 7",
)]
fn loses_refundable_education_credit(
    under_24: Param<FirstBirthYearUnder24>,
    credit: In<OpportunityCredit>,
    status: In<FilingStatus>,
    people: List<Person, BirthDate>,
    little: In<LittleOwnSupport>,
) -> Eval<bool> {
    let (under_24, status) = read_all!(under_24, status)?;
    if status == FilingStatus::MarriedJoint
        || !people.any(BirthDate, |born| u32::from(born.year()) >= under_24)?
        || credit.get()? == Money::ZERO
    {
        return Ok(false);
    }
    little.get()
}

// The law uses the age test of Form 8615, where someone born on January 1 is a year older (section
// 25A(i)). The instructions for Form 8863 don't say so. It can matter at 18, 19 and 24.
#[rule(
    fact = found::UnclearStudentAge,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8863, line 7",
)]
fn unclear_student_age(
    under_24: Param<FirstBirthYearUnder24>,
    under_19: Param<FirstBirthYearUnder19>,
    loses: In<LosesRefundableEducationCredit>,
    people: List<Person, BirthDate>,
) -> Eval<bool> {
    if !loses.get()? {
        return Ok(false);
    }
    let (under_24, under_19) = read_all!(under_24, under_19)?;
    people.any(BirthDate, |born| {
        let year = u32::from(born.year());
        (born.month(), born.day()) == (1, 1) && [under_24, under_19, under_19 + 1].contains(&year)
    })
}

#[rule(
    fact = RefundableOpportunityCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 8863, line 8; Form 1040, line 29",
)]
fn refundable_opportunity_credit(
    rate: Param<OpportunityCreditRefundableRate>,
    credit: In<OpportunityCredit>,
    loses: In<LosesRefundableEducationCredit>,
    unclear: In<unhandled::UnclearStudentAge>,
) -> Eval<Money> {
    let (rate, credit, loses, _) = read_all!(rate, credit, loses, unclear)?;
    if loses {
        return Ok(Money::ZERO);
    }
    Ok((credit * rate).round(DOLLAR, Rounding::HalfUp))
}

#[rule(
    fact = NonrefundableOpportunityCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 8863, line 9",
)]
fn nonrefundable_opportunity_credit(
    credit: In<OpportunityCredit>,
    refundable: In<RefundableOpportunityCredit>,
) -> Eval<Money> {
    let (credit, refundable) = read_all!(credit, refundable)?;
    Ok(credit - refundable)
}

#[rule(
    fact = LifetimeCosts,
    scope = Return,
    years = 2023..,
    cite = "Form 8863, line 10",
)]
fn lifetime_costs(
    paid: In<PaidForCollege>,
    room: In<EducationCreditRoom>,
    claimed: In<IsClaimed>,
    unusual: In<unhandled::UnusualEducation>,
    students: List<Students, student::LifetimeCosts>,
) -> Eval<Money> {
    if !paid.get()? || room.get()? == Money::ZERO || claimed.get()? {
        return Ok(Money::ZERO);
    }
    let (total, _) = join(students.sum(student::LifetimeCosts), unusual.get())?;
    Ok(total)
}

#[rule(
    fact = LifetimeCostsThatCount,
    scope = Return,
    years = 2023..,
    cite = "Form 8863, line 11",
)]
fn lifetime_costs_that_count(
    most: Param<LifetimeCreditCostsMost>,
    costs: In<LifetimeCosts>,
) -> Eval<Money> {
    let (most, costs) = read_all!(most, costs)?;
    Ok(costs.min(most))
}

#[rule(
    fact = LifetimeCreditBeforeIncome,
    scope = Return,
    years = 2023..,
    cite = "Form 8863, line 12",
)]
fn lifetime_credit_before_income(
    rate: Param<LifetimeCreditRate>,
    costs: In<LifetimeCostsThatCount>,
) -> Eval<Money> {
    let (rate, costs) = read_all!(rate, costs)?;
    Ok((costs * rate).round(DOLLAR, Rounding::HalfUp))
}

#[rule(
    fact = LifetimeCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 8863, line 18",
)]
fn lifetime_credit(
    credit: In<LifetimeCreditBeforeIncome>,
    rate: In<EducationCreditRate>,
) -> Eval<Money> {
    let (credit, rate) = read_all!(credit, rate)?;
    Ok((credit * rate).round(DOLLAR, Rounding::HalfUp))
}

// The credits on lines 6d and 6l of Schedule 3 stop the return.
#[rule(
    fact = TaxForEducationCredits,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8863, Credit Limit Worksheet, lines 4 to 6",
)]
fn tax_for_education_credits(
    tax: In<TaxBeforeCredits>,
    foreign: In<ForeignTaxCredit>,
    care: In<CareCredit>,
) -> Eval<Money> {
    let (tax, foreign, care) = read_all!(tax, foreign, care)?;
    Ok((tax - foreign - care).max(Money::ZERO))
}

#[rule(
    fact = EducationCredits,
    scope = Return,
    years = 2023..,
    cite = "Form 8863, line 19; Instructions for Form 8863, Credit Limit Worksheet; Schedule 3 (Form 1040), line 3",
)]
fn education_credits(
    opportunity: In<NonrefundableOpportunityCredit>,
    lifetime: In<LifetimeCredit>,
    tax: In<TaxForEducationCredits>,
) -> Eval<Money> {
    let (opportunity, lifetime) = read_all!(opportunity, lifetime)?;
    let credits = opportunity + lifetime;
    if credits == Money::ZERO {
        return Ok(Money::ZERO);
    }
    Ok(credits.min(tax.get()?))
}

#[rule(
    fact = needs::Form8863,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8863, Purpose of Form",
)]
fn needs_form_8863(
    refundable: In<RefundableOpportunityCredit>,
    credits: In<EducationCredits>,
) -> Eval<bool> {
    let (refundable, credits) = read_all!(refundable, credits)?;
    Ok(refundable != Money::ZERO || credits != Money::ZERO)
}

pub const RULES: &[Rule] = &[
    HAS_OPPORTUNITY_YEARS_LEFT,
    STUDIES_FOR_DEGREE,
    IN_FIRST_FOUR_YEARS,
    CAN_HAVE_OPPORTUNITY_CREDIT,
    OPPORTUNITY_COSTS,
    OPPORTUNITY_COSTS_OVER_FULL,
    OPPORTUNITY_CREDIT_OVER_FULL,
    STUDENTS_OPPORTUNITY_CREDIT,
    STUDENTS_LIFETIME_COSTS,
    EDUCATION_CREDIT_INCOME_LIMIT,
    EDUCATION_CREDIT_ROOM,
    EDUCATION_CREDIT_INCOME_RANGE,
    EDUCATION_CREDIT_RATE,
    UNUSUAL_EDUCATION,
    OPPORTUNITY_CREDIT_BEFORE_INCOME,
    OPPORTUNITY_CREDIT,
    LOSES_REFUNDABLE_EDUCATION_CREDIT,
    UNCLEAR_STUDENT_AGE,
    REFUNDABLE_OPPORTUNITY_CREDIT,
    NONREFUNDABLE_OPPORTUNITY_CREDIT,
    LIFETIME_COSTS,
    LIFETIME_COSTS_THAT_COUNT,
    LIFETIME_CREDIT_BEFORE_INCOME,
    LIFETIME_CREDIT,
    TAX_FOR_EDUCATION_CREDITS,
    EDUCATION_CREDITS,
    NEEDS_FORM_8863,
];

#[cfg(test)]
mod tests;
