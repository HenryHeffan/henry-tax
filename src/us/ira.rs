//! The deduction for money put into traditional IRAs.

use std::num::NonZeroU32;

use super::numbers::{
    BornBeforeYearFor50, IraDeductionEnd, IraDeductionEndSpouseHasPlan, IraDeductionLeast,
    IraDeductionRange, IraDeductionRangeSpouseHasPlan, IraDeductionRate, IraDeductionRateAt50,
    IraDeductionRateSpouseHasPlan, IraDeductionRateSpouseHasPlanAt50, IraLimit, IraLimitAt50,
};
use super::unhandled::{ExcessIra, UnusualIra};
use super::{
    Adjustments, Benefits, EarlyWithdrawalPenalty, HsaDeduction, IraDeduction, IraDeductionIncome,
    PeopleWithWorkPlan, TotalIncome, TotalWages, found, person,
};
use crate::engine::{
    Date, Eval, In, List, Money, Param, Person, Return, RoundTo, Rounding, Rule, any_known, join,
    read_all, rule,
};
use crate::facts::person::{self as facts_person, BirthDate, RothIraContributions};
use crate::facts::retirement_forms::{Code, Ira};
use crate::facts::{FilingStatus, PutMoneyInIra, RetirementCode, RetirementForms, W2s, w2s};

const TEN: RoundTo = RoundTo::Dollars(NonZeroU32::MIN.saturating_add(9));

fn is_50(birth: Date, before: u32) -> bool {
    u32::from(birth.year()) < before
}

// A plan from self-employment would count too, but it stops the return.
#[rule(
    fact = person::HasWorkPlan,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 1, line 20, Were You Covered by a Retirement Plan; Form W-2, box 13",
)]
fn has_work_plan(forms: List<W2s, w2s::RetirementPlan>) -> Eval<bool> {
    forms.any(w2s::RetirementPlan, |yes| yes)
}

#[rule(
    fact = PeopleWithWorkPlan,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, \"IRA Deduction Worksheet\", lines 1a and 1b",
)]
fn people_with_work_plan(people: List<Person, person::HasWorkPlan>) -> Eval<u32> {
    let count = people.only(person::HasWorkPlan, |yes| yes).count()?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

#[rule(
    fact = person::IraContributions,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 1040, \"IRA Deduction Worksheet\", line 11",
)]
fn ira_contributions(
    any: In<PutMoneyInIra>,
    amount: In<facts_person::IraContributions>,
) -> Eval<Money> {
    if !any.get()? {
        return Ok(Money::ZERO);
    }
    Ok(amount.get()?.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = person::IraLimit,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 1040, \"IRA Deduction Worksheet\", line 1b",
)]
fn ira_limit(
    limit: Param<IraLimit>,
    limit_at_50: Param<IraLimitAt50>,
    before: Param<BornBeforeYearFor50>,
    birth: In<BirthDate>,
) -> Eval<Money> {
    let (limit, limit_at_50, before, birth) = read_all!(limit, limit_at_50, before, birth)?;
    Ok(if is_50(birth, before) {
        limit_at_50
    } else {
        limit
    })
}

// The instructions don't say whether someone who turns 50 on January 1 counts as 50 the day before.
#[rule(
    fact = person::UnusualIra,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 1, line 20, item 2",
)]
fn person_unusual_ira(
    before: Param<BornBeforeYearFor50>,
    status: In<FilingStatus>,
    birth: In<BirthDate>,
    amount: In<person::IraContributions>,
    roth: In<RothIraContributions>,
) -> Eval<bool> {
    if amount.get()? == Money::ZERO {
        return Ok(false);
    }
    any_known([
        read_all!(before, birth).map(|(before, birth)| {
            u32::from(birth.year()) == before && birth.month() == 1 && birth.day() == 1
        }),
        join(status.get(), roth.get())
            .map(|(status, roth)| status == FilingStatus::MarriedJoint && roth != Money::ZERO),
    ])
}

// With benefits, only a plan at work makes the usual worksheets wrong. Without one, the deduction would
// still have to come off the income that decides how much of the benefits is taxed.
#[rule(
    fact = found::UnusualIra,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 1, line 20, item 2; lines 6a and 6b, \"Exception\"; \
            \"IRA Deduction Worksheet\", line 10",
)]
fn unusual_ira(
    status: In<FilingStatus>,
    benefits: In<Benefits>,
    wages: In<TotalWages>,
    amounts: List<Person, person::IraContributions>,
    limits: List<Person, person::IraLimit>,
    unusual: List<Person, person::UnusualIra>,
) -> Eval<bool> {
    if amounts.sum(person::IraContributions)? == Money::ZERO {
        return Ok(false);
    }
    let limits = limits.sum(person::IraLimit);
    any_known([
        benefits.get().map(|benefits| benefits != Money::ZERO),
        read_all!(status, wages).and_then(|(status, wages)| {
            Ok(status == FilingStatus::MarriedJoint && wages < limits?)
        }),
        unusual.any(person::UnusualIra, |yes| yes),
    ])
}

// Only the spouse who earned less can count the other's pay. A couple with less pay than both their
// limits stops for another reason.
#[rule(
    fact = person::ExcessIra,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 1040, \"IRA Deduction Worksheet\", line 12; Publication 590-A, How Much Can Be Contributed",
)]
fn person_excess_ira(
    limit: In<person::IraLimit>,
    wages: In<TotalWages>,
    own: List<W2s, w2s::Wages>,
    any: In<PutMoneyInIra>,
    amount: In<facts_person::IraContributions>,
    roth: In<RothIraContributions>,
) -> Eval<bool> {
    if !any.get()? {
        return Ok(false);
    }
    // To the cent, because rounding both amounts could put someone at the limit over it.
    let own = own.sum(w2s::Wages);
    let ((limit, wages, amount, roth), own) = join(read_all!(limit, wages, amount, roth), own)?;
    let wages = if own + own >= wages { own } else { wages };
    Ok(amount + roth > limit.min(wages))
}

#[rule(
    fact = found::ExcessIra,
    scope = Return,
    years = 2023..,
    cite = "Publication 590-A, Excess Contributions",
)]
fn excess_ira(
    any: In<PutMoneyInIra>,
    people: List<Person, person::ExcessIra>,
    amounts: List<Person, facts_person::IraContributions>,
    roth: List<Person, RothIraContributions>,
    wages: In<TotalWages>,
) -> Eval<bool> {
    if !any.get()? {
        return Ok(false);
    }
    // Together, a couple can't put in more than they were both paid. With traditional IRAs, less pay
    // than their limits already stops the return.
    let amounts = join(
        amounts.sum(facts_person::IraContributions),
        roth.sum(RothIraContributions),
    );
    any_known([
        people.any(person::ExcessIra, |yes| yes),
        join(amounts, wages.get()).map(|((amounts, roth), wages)| {
            amounts == Money::ZERO && roth.round(RoundTo::Dollar, Rounding::HalfUp) > wages
        }),
    ])
}

#[rule(
    fact = IraDeductionIncome,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, \"IRA Deduction Worksheet\", lines 3 to 5",
)]
fn ira_deduction_income(
    income: In<TotalIncome>,
    adjustments: In<Adjustments>,
    penalty: In<EarlyWithdrawalPenalty>,
    hsa: In<HsaDeduction>,
) -> Eval<Money> {
    let (income, adjustments, penalty, hsa) = read_all!(income, adjustments, penalty, hsa)?;
    Ok(income - adjustments - penalty - hsa)
}

// Without a plan for either of them, income doesn't matter.
#[rule(
    fact = person::MostIraDeduction,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 1040, \"IRA Deduction Worksheet\", lines 1 to 7",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each number on the worksheet"
)]
fn most_ira_deduction(
    before: Param<BornBeforeYearFor50>,
    least: Param<IraDeductionLeast>,
    end: Param<IraDeductionEnd>,
    end_spouse: Param<IraDeductionEndSpouseHasPlan>,
    range: Param<IraDeductionRange>,
    range_spouse: Param<IraDeductionRangeSpouseHasPlan>,
    rate: Param<IraDeductionRate>,
    rate_at_50: Param<IraDeductionRateAt50>,
    rate_spouse: Param<IraDeductionRateSpouseHasPlan>,
    rate_spouse_at_50: Param<IraDeductionRateSpouseHasPlanAt50>,
    status: In<FilingStatus>,
    birth: In<BirthDate>,
    limit: In<person::IraLimit>,
    has_plan: In<person::HasWorkPlan>,
    plans: In<PeopleWithWorkPlan>,
    income: In<IraDeductionIncome>,
) -> Eval<Money> {
    let (limit, has_plan, plans) = read_all!(limit, has_plan, plans)?;
    if plans == 0 {
        return Ok(limit);
    }
    let (before, least, status, birth, income) = read_all!(before, least, status, birth, income)?;
    let is_50 = is_50(birth, before);
    let (end, range, rate) = if has_plan {
        let rate = if is_50 { rate_at_50.get() } else { rate.get() };
        (end.get()?(status), range.get()?(status), rate?(status))
    } else {
        let rate = if is_50 {
            rate_spouse_at_50.get()
        } else {
            rate_spouse.get()
        };
        (end_spouse.get()?, range_spouse.get()?, rate?)
    };
    let below = end - income;
    if below <= Money::ZERO {
        return Ok(Money::ZERO);
    }
    if below >= range {
        return Ok(limit);
    }
    Ok((below * rate).round(TEN, Rounding::Up).max(least))
}

// Someone may deduct less and call the rest nondeductible. We always deduct the most.
#[rule(
    fact = person::IraDeduction,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 1040, \"IRA Deduction Worksheet\", line 12",
)]
fn person_ira_deduction(
    amount: In<person::IraContributions>,
    most: In<person::MostIraDeduction>,
    wages: In<TotalWages>,
    unusual: In<UnusualIra>,
    excess: In<ExcessIra>,
) -> Eval<Money> {
    let amount = amount.get()?;
    if amount == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let (most, wages, _, _) = read_all!(most, wages, unusual, excess)?;
    Ok(amount.min(most).min(wages))
}

#[rule(
    fact = IraDeduction,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, \"IRA Deduction Worksheet\", line 12; Schedule 1 (Form 1040), line 20",
)]
fn ira_deduction(people: List<Person, person::IraDeduction>, excess: In<ExcessIra>) -> Eval<Money> {
    // Too much in a Roth IRA has the same tax, even without a deduction.
    let (total, _) = join(people.sum(person::IraDeduction), excess.get())?;
    Ok(total)
}

#[rule(
    fact = person::NondeductibleIra,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 1, line 20; Form 8606, line 1",
)]
fn nondeductible_ira(
    amount: In<person::IraContributions>,
    deduction: In<person::IraDeduction>,
) -> Eval<Money> {
    let (amount, deduction) = read_all!(amount, deduction)?;
    Ok(amount - deduction)
}

#[rule(
    fact = person::NondeductibleIraAndPayment,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 1040, lines 4a and 4b, Exception 2",
)]
fn person_nondeductible_ira_and_payment(
    amount: In<person::NondeductibleIra>,
    forms: List<RetirementForms, (Code, Ira)>,
) -> Eval<bool> {
    let payments = forms
        .only(Ira, |yes| yes)
        .only(Code, |code| code != RetirementCode::RothQ);
    if payments.count()? == 0 {
        return Ok(false);
    }
    Ok(amount.get()? != Money::ZERO)
}

#[rule(
    fact = found::NondeductibleIraAndPayment,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, lines 4a and 4b, Exception 2",
)]
fn nondeductible_ira_and_payment(
    people: List<Person, person::NondeductibleIraAndPayment>,
) -> Eval<bool> {
    people.any(person::NondeductibleIraAndPayment, |yes| yes)
}

pub const RULES: &[Rule] = &[
    HAS_WORK_PLAN,
    PEOPLE_WITH_WORK_PLAN,
    IRA_CONTRIBUTIONS,
    IRA_LIMIT,
    PERSON_UNUSUAL_IRA,
    UNUSUAL_IRA,
    PERSON_EXCESS_IRA,
    EXCESS_IRA,
    IRA_DEDUCTION_INCOME,
    MOST_IRA_DEDUCTION,
    PERSON_IRA_DEDUCTION,
    IRA_DEDUCTION,
    NONDEDUCTIBLE_IRA,
    PERSON_NONDEDUCTIBLE_IRA_AND_PAYMENT,
    NONDEDUCTIBLE_IRA_AND_PAYMENT,
];

#[cfg(test)]
mod tests;
