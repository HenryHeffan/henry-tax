//! What only the forms need: which ones a return has, and amounts that they show in another way.

use super::found::ListedChildren;
use super::numbers::{Form8995Limit, LastBirthYear, MedicareWithholdingThreshold, ScheduleBLimit};
use super::unhandled::UnusualCareBenefits;
use super::{
    AdditionalDeductions, AdditionalMedicareWithheld, AgiOverInvestmentTaxLimit,
    AlternativeMinimumTax, BusinessDeduction, CapitalGainDistributions,
    CapitalGainsWithoutScheduleD, CareBenefits, CareCredit, ChildCreditsAfterIncome,
    EarnedIncomeCredit, EarnedIncomeCreditChildren, EducationCredits, ForeignTaxCredit,
    IncomeBeforeBusinessDeduction, IncomeTax, IraDistributions, IraPaymentsShown, IraRollover,
    MedicareWagesOverLimit, MinimumTaxBeforeRegularTax, NonrefundableCredits, OrdinaryDividends,
    OtherPayments, PensionPaymentsShown, PensionRollover, Pensions, SavingsCredit, TaxableInterest,
    TotalAdjustments, TotalOtherTaxes, TotalWages, Unemployment, Wages, dependent, dividend_form,
    interest_form, needs, person,
};
use super::{BusinessIncome, MedicareSelfEmploymentOverLimit};
use crate::engine::{
    Dependent, Eval, In, List, Money, Param, Person, Return, RoundTo, Rounding, Rule, all_known,
    any_known, join, read_all, rule,
};
use crate::facts::retirement_forms::{Code, Gross, Ira};
use crate::facts::{
    DividendForms, FilingStatus, InterestForms, RetirementCode, RetirementForms, W2s,
    dependent as child, dividend_forms, interest_forms, w2s,
};

// Every other kind of wages stops the return, such as taxable childcare benefits (line 1e).
#[rule(
    fact = TotalWages,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, line 1z",
)]
fn total_wages(wages: In<Wages>, care: In<UnusualCareBenefits>) -> Eval<Money> {
    let (wages, _) = read_all!(wages, care)?;
    Ok(wages)
}

// Only shown when some of it isn't taxed. Code Q is always a Roth IRA, but the IRA box isn't marked
// for those.
#[rule(
    fact = IraPaymentsShown,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, lines 4a and 4b; Instructions for Form 1099-R, box 7",
)]
fn ira_payments_shown(
    roth: List<RetirementForms, (Code, Gross)>,
    others: List<RetirementForms, (Code, Ira, Gross)>,
    taxable: In<IraDistributions>,
) -> Eval<Money> {
    let roth = roth.only(Code, is_roth).sum(Gross);
    let others = others
        .only(Code, |code| !is_roth(code))
        .only(Ira, |yes| yes)
        .sum(Gross);
    let ((roth, others), taxable) = join(join(roth, others), taxable.get())?;
    Ok(shown(roth + others, taxable))
}

#[rule(
    fact = PensionPaymentsShown,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, lines 5a and 5b",
)]
fn pension_payments_shown(
    forms: List<RetirementForms, (Code, Ira, Gross)>,
    taxable: In<Pensions>,
) -> Eval<Money> {
    let gross = forms
        .only(Code, |code| !is_roth(code))
        .only(Ira, |yes| !yes)
        .sum(Gross);
    let (gross, taxable) = join(gross, taxable.get())?;
    Ok(shown(gross, taxable))
}

fn is_roth(code: RetirementCode) -> bool {
    code == RetirementCode::RothQ
}

/// The line is left blank when all of it is taxed.
fn shown(gross: Money, taxable: Money) -> Money {
    let gross = gross.round(RoundTo::Dollar, Rounding::HalfUp);
    if gross == taxable { Money::ZERO } else { gross }
}

#[rule(
    fact = IraRollover,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, lines 4a and 4b, Exception 1 (line 4c in 2025)",
)]
fn ira_rollover(forms: List<RetirementForms, (Ira, Code)>) -> Eval<bool> {
    let rolled = |code| code == RetirementCode::DirectRolloverG;
    Ok(forms.only(Ira, |yes| yes).only(Code, rolled).count()? > 0)
}

#[rule(
    fact = PensionRollover,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, lines 5a and 5b, Rollovers (line 5c in 2025)",
)]
fn pension_rollover(forms: List<RetirementForms, (Ira, Code)>) -> Eval<bool> {
    let rolled = |code| code == RetirementCode::DirectRolloverG;
    Ok(forms.only(Ira, |yes| !yes).only(Code, rolled).count()? > 0)
}

#[rule(
    fact = CapitalGainsWithoutScheduleD,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 7 (line 7a in 2025), Exception 1",
)]
fn capital_gains_without_schedule_d(
    gains: In<CapitalGainDistributions>,
    schedule_d: In<needs::ScheduleD>,
) -> Eval<bool> {
    let (gains, schedule_d) = read_all!(gains, schedule_d)?;
    Ok(gains != Money::ZERO && !schedule_d)
}

#[rule(
    fact = interest_form::Listed,
    scope = InterestForms,
    years = 2023..,
    cite = "Schedule B (Form 1040), line 1",
)]
fn interest_listed(
    interest: In<interest_forms::Interest>,
    bonds: In<interest_forms::UsBondInterest>,
) -> Eval<Money> {
    let (interest, bonds) = read_all!(interest, bonds)?;
    Ok((interest + bonds).round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = dividend_form::Listed,
    scope = DividendForms,
    years = 2023..,
    cite = "Schedule B (Form 1040), line 5",
)]
fn dividends_listed(dividends: In<dividend_forms::Ordinary>) -> Eval<Money> {
    Ok(dividends.get()?.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = needs::Schedule1,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 1",
)]
fn needs_schedule_1(
    unemployment: In<Unemployment>,
    business: In<BusinessIncome>,
    adjustments: In<TotalAdjustments>,
) -> Eval<bool> {
    let (unemployment, business, adjustments) = read_all!(unemployment, business, adjustments)?;
    Ok([unemployment, business, adjustments]
        .iter()
        .any(|amount| *amount != Money::ZERO))
}

#[rule(
    fact = needs::Schedule1a,
    scope = Return,
    years = 2025..,
    cite = "Schedule 1-A (Form 1040), line 38",
)]
fn needs_schedule_1a(total: In<AdditionalDeductions>) -> Eval<bool> {
    Ok(total.get()? != Money::ZERO)
}

#[rule(
    fact = needs::Schedule2,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 2",
)]
fn needs_schedule_2(
    minimum_tax: In<AlternativeMinimumTax>,
    others: In<TotalOtherTaxes>,
) -> Eval<bool> {
    let (minimum_tax, others) = read_all!(minimum_tax, others)?;
    Ok(minimum_tax + others != Money::ZERO)
}

#[rule(
    fact = needs::Schedule3,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 3",
)]
fn needs_schedule_3(
    foreign: In<ForeignTaxCredit>,
    care: In<CareCredit>,
    education: In<EducationCredits>,
    savings: In<SavingsCredit>,
    credits: In<NonrefundableCredits>,
    payments: In<OtherPayments>,
) -> Eval<bool> {
    let (foreign, care, education, savings, credits, payments) =
        read_all!(foreign, care, education, savings, credits, payments)?;
    Ok([foreign, care, education, savings, credits, payments]
        .iter()
        .any(|amount| *amount != Money::ZERO))
}

#[rule(
    fact = needs::Form2441,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 2441, Purpose of Form",
)]
fn needs_form_2441(credit: In<CareCredit>, benefits: In<CareBenefits>) -> Eval<bool> {
    let (credit, benefits) = read_all!(credit, benefits)?;
    Ok(credit != Money::ZERO || benefits != Money::ZERO)
}

#[rule(
    fact = needs::Schedule8812,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Schedule 8812 (Form 1040), Purpose of Form",
)]
fn needs_schedule_8812(credits: In<ChildCreditsAfterIncome>) -> Eval<bool> {
    Ok(credits.get()? != Money::ZERO)
}

#[rule(
    fact = needs::ScheduleB,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Schedule B (Form 1040), Purpose of Form",
)]
fn needs_schedule_b(
    limit: Param<ScheduleBLimit>,
    interest: In<TaxableInterest>,
    dividends: In<OrdinaryDividends>,
    foreign: In<crate::facts::HadForeignAccount>,
) -> Eval<bool> {
    let limit = limit.get()?;
    any_known([
        foreign.get(),
        interest.get().map(|interest| interest > limit),
        dividends.get().map(|dividends| dividends > limit),
    ])
}

#[rule(
    fact = needs::Form8959,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8959, Who Must File",
)]
fn needs_form_8959(
    one_job: Param<MedicareWithholdingThreshold>,
    jobs: List<W2s, w2s::MedicareWages>,
    over: In<MedicareWagesOverLimit>,
    business: In<MedicareSelfEmploymentOverLimit>,
    withheld: In<AdditionalMedicareWithheld>,
) -> Eval<bool> {
    let ((one_job, over, business, withheld), most) = join(
        read_all!(one_job, over, business, withheld),
        jobs.largest(w2s::MedicareWages),
    )?;
    let one_is_over = most.is_some_and(|most| most > one_job);
    Ok(one_is_over || over + business + withheld != Money::ZERO)
}

#[rule(
    fact = needs::Form8960,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8960, Who Must File",
)]
fn needs_form_8960(over: In<AgiOverInvestmentTaxLimit>) -> Eval<bool> {
    Ok(over.get()? != Money::ZERO)
}

// Line 7 is more than line 10. The other reasons to file need credits that stop the return.
#[rule(
    fact = needs::Form6251,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 6251, Who Must File",
)]
fn needs_form_6251(
    minimum: In<MinimumTaxBeforeRegularTax>,
    income_tax: In<IncomeTax>,
    foreign: In<ForeignTaxCredit>,
) -> Eval<bool> {
    let (minimum, income_tax, foreign) = read_all!(minimum, income_tax, foreign)?;
    Ok(minimum > income_tax - foreign)
}

#[rule(
    fact = needs::Form8889,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8889, Who Must File",
)]
fn needs_form_8889(people: List<Person, person::HasHsa>) -> Eval<bool> {
    people.any(person::HasHsa, |yes| yes)
}

#[rule(
    fact = needs::Form8606,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 1, line 20",
)]
fn needs_form_8606(people: List<Person, person::NondeductibleIra>) -> Eval<bool> {
    people.any(person::NondeductibleIra, |amount| amount != Money::ZERO)
}

#[rule(
    fact = needs::Form8995,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8995, Who Can Take the Deduction",
)]
fn needs_form_8995(
    limit: Param<Form8995Limit>,
    status: In<FilingStatus>,
    income: In<IncomeBeforeBusinessDeduction>,
    deduction: In<BusinessDeduction>,
) -> Eval<bool> {
    let (limit, status, income, deduction) = read_all!(limit, status, income, deduction)?;
    Ok(deduction != Money::ZERO && income <= limit(status))
}

#[rule(
    fact = needs::Form8995a,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8995, Who Can Take the Deduction",
)]
fn needs_form_8995a(
    limit: Param<Form8995Limit>,
    status: In<FilingStatus>,
    income: In<IncomeBeforeBusinessDeduction>,
    deduction: In<BusinessDeduction>,
) -> Eval<bool> {
    let (limit, status, income, deduction) = read_all!(limit, status, income, deduction)?;
    Ok(deduction != Money::ZERO && income > limit(status))
}

#[rule(
    fact = needs::ScheduleEic,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 27 (line 27a in 2025), To Take the EIC",
)]
fn needs_schedule_eic(credit: In<EarnedIncomeCredit>, children: In<ListedChildren>) -> Eval<bool> {
    all_known([
        credit.get().map(|credit| credit != Money::ZERO),
        children.get(),
    ])
}

// When no child has a valid number, the schedule still says that there is a child. Relatives never go
// on it.
#[rule(
    fact = dependent::CanBeOnScheduleEic,
    scope = Dependent,
    years = 2023..,
    cite = "Schedule EIC (Form 1040), Qualifying child doesn't have an SSN",
)]
fn can_be_on_schedule_eic(
    child: In<dependent::Supported>,
    counts: In<dependent::CountsForEarnedIncomeCredit>,
    others: In<EarnedIncomeCreditChildren>,
) -> Eval<bool> {
    all_known([
        child.get(),
        any_known([counts.get(), others.get().map(|others| others == 0)]),
    ])
}

#[rule(
    fact = dependent::BirthYear,
    scope = Dependent,
    years = 2023..,
    cite = "Schedule EIC (Form 1040), line 3",
)]
fn birth_year(born: In<child::BirthDate>) -> Eval<u32> {
    Ok(u32::from(born.get()?.year()))
}

// A child who was born or died during the year has 12 if they were there for more than half of the time they were
// alive. The question says so for one who died. For anyone else, more than half of the year but less than 7 months is 7.
#[rule(
    fact = dependent::MonthsAtHome,
    scope = Dependent,
    years = 2023..,
    cite = "Schedule EIC (Form 1040), line 6",
)]
fn months_at_home(
    last: Param<LastBirthYear>,
    born: In<child::BirthDate>,
    all_year: In<child::LivedWithYouAllYear>,
    months: In<child::MonthsLivedWithYou>,
) -> Eval<u32> {
    let last = last.get()?;
    if all_year.get()? || u32::from(born.get()?.year()) == last {
        return Ok(12);
    }
    months.get().map(|months| months.clamp(7, 12))
}

pub const RULES: &[Rule] = &[
    TOTAL_WAGES,
    IRA_PAYMENTS_SHOWN,
    PENSION_PAYMENTS_SHOWN,
    IRA_ROLLOVER,
    PENSION_ROLLOVER,
    CAPITAL_GAINS_WITHOUT_SCHEDULE_D,
    INTEREST_LISTED,
    DIVIDENDS_LISTED,
    NEEDS_SCHEDULE_1,
    NEEDS_SCHEDULE_1A,
    NEEDS_SCHEDULE_2,
    NEEDS_SCHEDULE_3,
    NEEDS_SCHEDULE_8812,
    NEEDS_FORM_2441,
    NEEDS_SCHEDULE_EIC,
    CAN_BE_ON_SCHEDULE_EIC,
    BIRTH_YEAR,
    MONTHS_AT_HOME,
    NEEDS_SCHEDULE_B,
    NEEDS_FORM_8959,
    NEEDS_FORM_8960,
    NEEDS_FORM_6251,
    NEEDS_FORM_8606,
    NEEDS_FORM_8889,
    NEEDS_FORM_8995,
    NEEDS_FORM_8995A,
];

#[cfg(test)]
mod tests;
