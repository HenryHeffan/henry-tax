//! Which other forms go with a Massachusetts return, and what only a form asks.

use super::{
    AllInterestAndDividends, BankInterest, CampaignFundGifts, Dependents, FamilySize,
    IraDistributions, OtherDeductions, OtherWithheld, needs,
};
use crate::engine::{Eval, In, List, Money, Person, Return, Rule, join, read_all, rule};
use crate::facts::massachusetts_person::GivesToCampaignFund;
use crate::facts::person::BirthDate;
use crate::us;

// US bond interest and dividends count, even when Massachusetts taxes none of them.
#[rule(
    fact = needs::ScheduleB,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Schedule B, You must file Massachusetts Schedule B if you had",
)]
fn needs_schedule_b(
    all: In<AllInterestAndDividends>,
    banks: In<BankInterest>,
    gains: In<us::CapitalGainDistributions>,
) -> Eval<bool> {
    let (all, banks, gains) = read_all!(all, banks, gains)?;
    Ok(all > banks || gains != Money::ZERO)
}

#[rule(
    fact = needs::ScheduleD,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Schedule D, line 6",
)]
fn needs_schedule_d(gains: In<us::CapitalGainDistributions>) -> Eval<bool> {
    Ok(gains.get()? != Money::ZERO)
}

#[rule(
    fact = needs::ScheduleX,
    scope = Return,
    years = 2023..,
    cite = "Form 1, line 9",
)]
fn needs_schedule_x(iras: In<IraDistributions>) -> Eval<bool> {
    Ok(iras.get()? != Money::ZERO)
}

#[rule(
    fact = needs::ScheduleY,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 15",
)]
fn needs_schedule_y(deductions: In<OtherDeductions>) -> Eval<bool> {
    Ok(deductions.get()? != Money::ZERO)
}

#[rule(
    fact = needs::Schedule62Wh,
    scope = Return,
    years = 2025..,
    cite = "Form 1 (2025), line 38b; Schedule 62-WH (2025)",
)]
fn needs_schedule_62_wh(withheld: In<OtherWithheld>) -> Eval<bool> {
    Ok(withheld.get()? != Money::ZERO)
}

#[rule(
    fact = FamilySize,
    scope = Return,
    years = 2023..,
    cite = "Schedule HC Instructions, line 1c",
)]
fn family_size(people: List<Person, BirthDate>, dependents: In<Dependents>) -> Eval<u32> {
    let (people, dependents) = join(people.count(), dependents.get())?;
    Ok(u32::try_from(people)
        .unwrap_or(u32::MAX)
        .saturating_add(dependents))
}

#[rule(
    fact = CampaignFundGifts,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Voluntary Contribution to State Election Campaign Fund",
)]
fn campaign_fund_gifts(people: List<Person, GivesToCampaignFund>) -> Eval<u32> {
    let count = people.only(GivesToCampaignFund, |yes| yes).count()?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

pub const RULES: &[Rule] = &[
    NEEDS_SCHEDULE_B,
    NEEDS_SCHEDULE_D,
    NEEDS_SCHEDULE_X,
    NEEDS_SCHEDULE_Y,
    NEEDS_SCHEDULE_62_WH,
    FAMILY_SIZE,
    CAMPAIGN_FUND_GIFTS,
];
