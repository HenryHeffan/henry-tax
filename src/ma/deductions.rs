//! Massachusetts deductions and exemptions.

use super::numbers::{
    BlindExemption as BlindAmount, BornBeforeFor65, PersonalExemption as PersonalAmount,
    RentDeductionLimit, RentShare, RetirementContributionLimit, SeniorExemption as SeniorAmount,
};
use super::unhandled::{GaveOtherThings, OtherDeductions as Unhandled, UnclearAge, UnclearRent};
use super::{
    BlindExemption, BlindPeople, CharitableGifts, DependentExemption, ExemptionsOnGains,
    ExemptionsOnInterest, Income, IncomeAfterDeductions, IncomeAfterExemptions,
    InterestAndDividends, MedicalExemption, OtherDeductions, PeopleOver65, PersonalExemption, Rent,
    RentDeduction, SeniorExemption, TotalDeductions, TotalExemptions, UsesExcessExemptions, person,
};
use crate::engine::{
    Eval, In, List, Money, Param, Person, Return, RoundTo, Rounding, Rule, join, read_all, rule,
};
use crate::facts::person::{BirthDate, Blind};
use crate::facts::w2s::{self, other};
use crate::facts::{Box14Kind, FilingStatus, W2s, massachusetts};
use crate::us;
use crate::us::unhandled::{LargeGifts, OtherStatus, SingleWithChildren, SomeoneDied};

fn dollars(amount: Money) -> Money {
    amount.round(RoundTo::Dollar, Rounding::HalfUp)
}

// The tax on a business counts like what is taken out of pay. Each spouse has their own limit, and
// what one of them doesn't use can't go to the other.
#[rule(
    fact = person::RetirementContributions,
    scope = Person,
    years = 2023..,
    cite = "Form 1 Instructions, line 11",
)]
fn retirement_contributions(
    limit: Param<RetirementContributionLimit>,
    social_security: List<W2s, w2s::SocialSecurityWithheld>,
    medicare: List<W2s, w2s::MedicareWithheld>,
    pensions: List<w2s::Other, (other::Kind, other::Amount)>,
    business: In<us::person::SelfEmploymentTax>,
) -> Eval<Money> {
    let limit = limit.get()?;
    let pensions = pensions
        .only(other::Kind, |kind| kind == Box14Kind::PublicPension414h)
        .sum(other::Amount);
    let withheld = join(
        social_security.sum(w2s::SocialSecurityWithheld),
        medicare.sum(w2s::MedicareWithheld),
    );
    let withheld = join(withheld, pensions);
    let (((social_security, medicare), pensions), business) = join(withheld, business.get())?;
    Ok(dollars(social_security + medicare + pensions + business).min(limit))
}

#[rule(
    fact = Rent,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 14, What Qualifies for the Rental Deduction?",
)]
fn rent(paid: In<massachusetts::Rent>) -> Eval<Money> {
    paid.get().map(dollars)
}

#[rule(
    fact = RentDeduction,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 14",
)]
fn rent_deduction(
    share: Param<RentShare>,
    limit: Param<RentDeductionLimit>,
    rent: In<Rent>,
    unclear: In<UnclearRent>,
    other_status: In<OtherStatus>,
) -> Eval<Money> {
    let (share, limit, rent, _, _) = read_all!(share, limit, rent, unclear, other_status)?;
    let half = (rent * share).round(RoundTo::Dollar, Rounding::HalfUp);
    Ok(half.min(limit))
}

// It is the federal amount without household goods and used clothing, even for someone who doesn't
// itemize on the federal return.
#[rule(
    fact = CharitableGifts,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Schedule Y, line 9c",
)]
fn charitable_gifts(
    money: In<us::GiftsOfMoney>,
    large: In<LargeGifts>,
    things: In<GaveOtherThings>,
) -> Eval<Money> {
    let (money, ..) = read_all!(money, large, things)?;
    Ok(money)
}

#[rule(
    fact = OtherDeductions,
    scope = Return,
    years = 2023..,
    cite = "Schedule Y, lines 1 to 19",
)]
fn other_deductions(
    penalty: In<us::EarlyWithdrawalPenalty>,
    hsa: In<us::HsaDeduction>,
    excess_hsa: In<us::unhandled::ExcessHsa>,
    gifts: In<CharitableGifts>,
    student_loans: In<us::StudentLoanDeduction>,
    unhandled: In<Unhandled>,
) -> Eval<Money> {
    let (penalty, hsa, _, gifts, student_loans, _) =
        read_all!(penalty, hsa, excess_hsa, gifts, student_loans, unhandled)?;
    Ok(penalty + hsa + gifts + student_loans)
}

#[rule(
    fact = TotalDeductions,
    scope = Return,
    years = 2023..,
    cite = "Form 1, lines 11 to 16",
)]
fn total_deductions(
    contributions: List<Person, person::RetirementContributions>,
    rent: In<RentDeduction>,
    other: In<OtherDeductions>,
) -> Eval<Money> {
    let (rent, other) = read_all!(rent, other)?;
    Ok(contributions.sum(person::RetirementContributions)? + rent + other)
}

#[rule(
    fact = IncomeAfterDeductions,
    scope = Return,
    years = 2023..,
    cite = "Form 1, line 17",
)]
fn income_after_deductions(income: In<Income>, deductions: In<TotalDeductions>) -> Eval<Money> {
    let (income, deductions) = read_all!(income, deductions)?;
    Ok((income - deductions).max(Money::ZERO))
}

// Someone who files as single, but should be a head of household, gets the wrong amounts here too.
#[rule(
    fact = PersonalExemption,
    scope = Return,
    years = 2023..,
    cite = "Form 1, line 2a",
)]
fn personal_exemption(
    amount: Param<PersonalAmount>,
    status: In<FilingStatus>,
    other_status: In<OtherStatus>,
    single_parent: In<SingleWithChildren>,
) -> Eval<Money> {
    let (amount, status, ..) = read_all!(amount, status, other_status, single_parent)?;
    Ok(amount(status))
}

// The return stops for a birthday on January 1, and when someone died.
#[rule(
    fact = person::IsOver65,
    scope = Person,
    years = 2023..,
    cite = "Form 1 Instructions, line 2c",
)]
fn is_over_65(year: Param<BornBeforeFor65>, born: In<BirthDate>) -> Eval<bool> {
    let (year, born) = read_all!(year, born)?;
    Ok(u32::from(born.year()) < year)
}

#[rule(
    fact = PeopleOver65,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 2c",
)]
fn people_over_65(
    people: List<Person, person::IsOver65>,
    unclear: In<UnclearAge>,
    died: In<SomeoneDied>,
) -> Eval<u32> {
    read_all!(unclear, died)?;
    let count = people.only(person::IsOver65, |yes| yes).count()?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

#[rule(
    fact = SeniorExemption,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 2c",
)]
fn senior_exemption(each: Param<SeniorAmount>, people: In<PeopleOver65>) -> Eval<Money> {
    let (each, people) = read_all!(each, people)?;
    Ok(each.times(people))
}

#[rule(
    fact = BlindPeople,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 2d",
)]
fn blind_people(people: List<Person, Blind>) -> Eval<u32> {
    let count = people.only(Blind, |yes| yes).count()?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

#[rule(
    fact = BlindExemption,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 2d",
)]
fn blind_exemption(each: Param<BlindAmount>, people: In<BlindPeople>) -> Eval<Money> {
    let (each, people) = read_all!(each, people)?;
    Ok(each.times(people))
}

#[rule(
    fact = MedicalExemption,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 2e, Medical/Dental Expenses",
)]
fn medical_exemption(itemizes: In<us::Itemizes>, medical: In<us::MedicalDeduction>) -> Eval<Money> {
    if !itemizes.get()? {
        return Ok(Money::ZERO);
    }
    medical.get()
}

#[rule(
    fact = TotalExemptions,
    scope = Return,
    years = 2023..,
    cite = "Form 1, lines 2a to 2g and 18",
)]
fn total_exemptions(
    personal: In<PersonalExemption>,
    dependents: In<DependentExemption>,
    senior: In<SeniorExemption>,
    blind: In<BlindExemption>,
    medical: In<MedicalExemption>,
) -> Eval<Money> {
    let (personal, dependents, senior, blind, medical) =
        read_all!(personal, dependents, senior, blind, medical)?;
    Ok(personal + dependents + senior + blind + medical)
}

#[rule(
    fact = IncomeAfterExemptions,
    scope = Return,
    years = 2023..,
    cite = "Form 1, line 19",
)]
fn income_after_exemptions(
    income: In<IncomeAfterDeductions>,
    exemptions: In<TotalExemptions>,
) -> Eval<Money> {
    let (income, exemptions) = read_all!(income, exemptions)?;
    Ok((income - exemptions).max(Money::ZERO))
}

#[rule(
    fact = ExemptionsOnInterest,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Schedule B, Line 36 and Schedule D, Line 20 Worksheet, lines 1 to 5",
)]
fn exemptions_on_interest(
    exemptions: In<TotalExemptions>,
    income: In<IncomeAfterDeductions>,
    interest: In<InterestAndDividends>,
) -> Eval<Money> {
    let (exemptions, income, interest) = read_all!(exemptions, income, interest)?;
    Ok((exemptions - income).max(Money::ZERO).min(interest))
}

#[rule(
    fact = ExemptionsOnGains,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Schedule B, Line 36 and Schedule D, Line 20 Worksheet, lines 6 to 8",
)]
fn exemptions_on_gains(
    exemptions: In<TotalExemptions>,
    income: In<IncomeAfterDeductions>,
    on_interest: In<ExemptionsOnInterest>,
    gains: In<us::CapitalGainDistributions>,
) -> Eval<Money> {
    let (exemptions, income, on_interest, gains) =
        read_all!(exemptions, income, on_interest, gains)?;
    let left = (exemptions - income).max(Money::ZERO) - on_interest;
    Ok(left.min(gains))
}

#[rule(
    fact = UsesExcessExemptions,
    scope = Return,
    years = 2023..,
    cite = "Form 1, line 24, excess exemptions",
)]
fn uses_excess_exemptions(
    on_interest: In<ExemptionsOnInterest>,
    on_gains: In<ExemptionsOnGains>,
) -> Eval<bool> {
    let (on_interest, on_gains) = read_all!(on_interest, on_gains)?;
    Ok(on_interest + on_gains != Money::ZERO)
}

pub const RULES: &[Rule] = &[
    RETIREMENT_CONTRIBUTIONS,
    RENT,
    RENT_DEDUCTION,
    CHARITABLE_GIFTS,
    OTHER_DEDUCTIONS,
    TOTAL_DEDUCTIONS,
    INCOME_AFTER_DEDUCTIONS,
    PERSONAL_EXEMPTION,
    IS_OVER_65,
    PEOPLE_OVER_65,
    SENIOR_EXEMPTION,
    BLIND_PEOPLE,
    BLIND_EXEMPTION,
    MEDICAL_EXEMPTION,
    TOTAL_EXEMPTIONS,
    INCOME_AFTER_EXEMPTIONS,
    EXEMPTIONS_ON_INTEREST,
    EXEMPTIONS_ON_GAINS,
    USES_EXCESS_EXEMPTIONS,
];
