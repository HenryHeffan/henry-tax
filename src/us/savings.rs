//! The credit for putting money into a retirement account (Form 8880), known as the saver's credit.
//!
//! Nobody has to ask for it. The questions only come up when the answers could change the credit.
//! Money put into an ABLE account and after-tax contributions to a plan count too, but someone who has
//! those says that they want another credit, which stops the return.

use std::num::NonZeroU32;

use super::numbers::{
    SavingsCreditHighestRate, SavingsCreditHighestRateLimit, SavingsCreditLastBirthYear,
    SavingsCreditLimit, SavingsCreditLowestRate, SavingsCreditMiddleRate,
    SavingsCreditMiddleRateLimit, SavingsCreditMost,
};
use super::{
    Agi, CareCredit, EducationCredits, ForeignTaxCredit, IsClaimed, SavingsCredit,
    SavingsCreditBeforeLimit, SavingsCreditRate, SavingsThatCount, SavingsWithdrawals,
    TaxBeforeCredits, TaxForSavingsCredit, found, needs, person, unhandled,
};
use crate::engine::{
    Date, Eval, In, List, Money, Param, Person, Rate, Return, RoundTo, Rounding, Rule, read_all,
    rule,
};
use crate::facts::person::{
    BirthDate, IraContributions, Own457bSavings, RothIraContributions, WasFullTimeStudent,
};
use crate::facts::w2s::coded::{Amount, Code};
use crate::facts::{self, FiledJointlyWhenWithdrawn, FilingStatus, PutMoneyInIra, W2Code, w2s};

const DOLLAR: RoundTo = RoundTo::Dollars(NonZeroU32::MIN);

fn dollars(amount: Money) -> Money {
    amount.round(DOLLAR, Rounding::HalfUp)
}

// Code H is a 501(c)(18)(D) plan, which stops the return. Code G isn't here, because it can include
// what an employer put in, and plans that don't count.
fn is_own_savings(code: W2Code) -> bool {
    use W2Code::{AA, BB, D, E, EE, F, S};
    matches!(code, D | E | F | S | AA | BB | EE)
}

// A dependent can't have the credit either, but the return stops for them.
fn too_young(last_year: u32, born: Date) -> bool {
    (u32::from(born.year()), born.month(), born.day()) > (last_year, 1, 1)
}

// The form doesn't say what to write for someone who can't have the credit. We leave out what they
// saved, so that the lines after it add up.
#[rule(
    fact = person::IraSavings,
    scope = Person,
    years = 2023..,
    cite = "Form 8880, line 1; Instructions for Form 8880, Who Can Take This Credit",
)]
fn ira_savings(
    last_year: Param<SavingsCreditLastBirthYear>,
    any: In<PutMoneyInIra>,
    traditional: In<IraContributions>,
    roth: In<RothIraContributions>,
    born: In<BirthDate>,
    student: In<WasFullTimeStudent>,
    claimed: In<IsClaimed>,
) -> Eval<Money> {
    if !any.get()? {
        return Ok(Money::ZERO);
    }
    let (last_year, born) = read_all!(last_year, born)?;
    let (traditional, roth) = read_all!(traditional, roth)?;
    let saved = dollars(traditional + roth);
    if saved == Money::ZERO || too_young(last_year, born) || student.get()? || claimed.get()? {
        return Ok(Money::ZERO);
    }
    Ok(saved)
}

#[rule(
    fact = person::DeferralsForCredit,
    scope = Person,
    years = 2023..,
    cite = "Form 8880, line 2; Instructions for Form 8880, Who Can Take This Credit, and line 2; \
            General Instructions for Forms W-2 and W-3, box 12",
)]
fn deferrals_for_credit(
    last_year: Param<SavingsCreditLastBirthYear>,
    known: List<w2s::Coded, (Code, Amount)>,
    unclear: List<w2s::Coded, (Code, Amount)>,
    own: In<Own457bSavings>,
    born: In<BirthDate>,
    student: In<WasFullTimeStudent>,
    claimed: In<IsClaimed>,
) -> Eval<Money> {
    let known = known.only(Code, is_own_savings).sum(Amount)?;
    let unclear = unclear.only(Code, |code| code == W2Code::G).sum(Amount)?;
    if known + unclear == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let (last_year, born) = read_all!(last_year, born)?;
    if too_young(last_year, born) || student.get()? || claimed.get()? {
        return Ok(Money::ZERO);
    }
    let own = if unclear == Money::ZERO {
        Money::ZERO
    } else {
        own.get()?.min(unclear)
    };
    Ok(dollars(known + own))
}

#[rule(
    fact = person::SavingsForCredit,
    scope = Person,
    years = 2023..,
    cite = "Form 8880, line 3",
)]
fn savings_for_credit(
    ira: In<person::IraSavings>,
    deferrals: In<person::DeferralsForCredit>,
) -> Eval<Money> {
    let (ira, deferrals) = read_all!(ira, deferrals)?;
    Ok(ira + deferrals)
}

// Both spouses' withdrawals go in both columns. The return's own 1099-Rs only have some of them.
#[rule(
    fact = SavingsWithdrawals,
    scope = Return,
    years = 2023..,
    cite = "Form 8880, line 4",
)]
fn savings_withdrawals(
    rate: In<SavingsCreditRate>,
    people: List<Person, person::SavingsForCredit>,
    withdrawn: In<facts::SavingsWithdrawals>,
) -> Eval<Money> {
    if rate.get()? == Rate::ZERO || people.sum(person::SavingsForCredit)? == Money::ZERO {
        return Ok(Money::ZERO);
    }
    Ok(dollars(withdrawn.get()?))
}

#[rule(
    fact = found::UnusualSavingsWithdrawals,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8880, line 4, Exception",
)]
fn unusual_savings_withdrawals(
    most: Param<SavingsCreditMost>,
    withdrawn: In<SavingsWithdrawals>,
    status: In<FilingStatus>,
    people: List<Person, person::SavingsForCredit>,
    jointly: In<FiledJointlyWhenWithdrawn>,
) -> Eval<bool> {
    let (most, withdrawn, status) = read_all!(most, withdrawn, status)?;
    if withdrawn == Money::ZERO || status != FilingStatus::MarriedJoint {
        return Ok(false);
    }
    // It doesn't matter whose they were if everyone who saved has the most that counts left.
    let matters = people.any(person::SavingsForCredit, |saved| {
        saved != Money::ZERO && saved - withdrawn < most
    })?;
    if !matters {
        return Ok(false);
    }
    Ok(!jointly.get()?)
}

#[rule(
    fact = person::SavingsAfterWithdrawals,
    scope = Person,
    years = 2023..,
    cite = "Form 8880, line 5",
)]
fn savings_after_withdrawals(
    savings: In<person::SavingsForCredit>,
    withdrawn: In<SavingsWithdrawals>,
) -> Eval<Money> {
    let (savings, withdrawn) = read_all!(savings, withdrawn)?;
    Ok((savings - withdrawn).max(Money::ZERO))
}

#[rule(
    fact = person::SavingsThatCount,
    scope = Person,
    years = 2023..,
    cite = "Form 8880, line 6",
)]
fn persons_savings_that_count(
    most: Param<SavingsCreditMost>,
    savings: In<person::SavingsAfterWithdrawals>,
) -> Eval<Money> {
    let (most, savings) = read_all!(most, savings)?;
    Ok(savings.min(most))
}

#[rule(
    fact = SavingsThatCount,
    scope = Return,
    years = 2023..,
    cite = "Form 8880, line 7",
)]
fn savings_that_count(
    people: List<Person, person::SavingsThatCount>,
    unusual: In<unhandled::UnusualSavingsWithdrawals>,
) -> Eval<Money> {
    unusual.get()?;
    people.sum(person::SavingsThatCount)
}

// It is zero if nobody saved anything or there is no tax to lower, so that nobody is asked for more.
#[rule(
    fact = SavingsCreditRate,
    scope = Return,
    years = 2023..,
    cite = "Form 8880, lines 8, 9 and 11",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each part of the printed table"
)]
fn savings_credit_rate(
    highest: Param<SavingsCreditHighestRate>,
    middle: Param<SavingsCreditMiddleRate>,
    lowest: Param<SavingsCreditLowestRate>,
    highest_until: Param<SavingsCreditHighestRateLimit>,
    middle_until: Param<SavingsCreditMiddleRateLimit>,
    lowest_until: Param<SavingsCreditLimit>,
    status: In<FilingStatus>,
    agi: In<Agi>,
    tax: In<TaxForSavingsCredit>,
    coded: List<w2s::Coded, Code>,
    any_ira: In<PutMoneyInIra>,
    traditional: List<Person, IraContributions>,
    roth: List<Person, RothIraContributions>,
) -> Eval<Rate> {
    let (highest, middle, lowest) = read_all!(highest, middle, lowest)?;
    let (highest_until, middle_until, lowest_until) =
        read_all!(highest_until, middle_until, lowest_until)?;
    let (status, agi) = read_all!(status, agi)?;
    if agi > lowest_until(status) || tax.get()? == Money::ZERO {
        return Ok(Rate::ZERO);
    }
    let saved_at_work = coded.any(Code, |code| is_own_savings(code) || code == W2Code::G)?;
    let saved = saved_at_work
        || any_ira.get()?
            && (traditional.any(IraContributions, |amount| amount != Money::ZERO)?
                || roth.any(RothIraContributions, |amount| amount != Money::ZERO)?);
    if !saved {
        return Ok(Rate::ZERO);
    }
    Ok(if agi <= highest_until(status) {
        highest
    } else if agi <= middle_until(status) {
        middle
    } else {
        lowest
    })
}

#[rule(
    fact = SavingsCreditBeforeLimit,
    scope = Return,
    years = 2023..,
    cite = "Form 8880, line 10",
)]
fn savings_credit_before_limit(
    rate: In<SavingsCreditRate>,
    savings: In<SavingsThatCount>,
) -> Eval<Money> {
    let rate = rate.get()?;
    if rate == Rate::ZERO {
        return Ok(Money::ZERO);
    }
    Ok((savings.get()? * rate).round(DOLLAR, Rounding::HalfUp))
}

// The credits on lines 6d and 6l of Schedule 3 stop the return.
#[rule(
    fact = TaxForSavingsCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 8880, line 11; Instructions for Form 8880, Credit Limit Worksheet",
)]
fn tax_for_savings_credit(
    tax: In<TaxBeforeCredits>,
    foreign: In<ForeignTaxCredit>,
    care: In<CareCredit>,
    education: In<EducationCredits>,
) -> Eval<Money> {
    let (tax, foreign, care, education) = read_all!(tax, foreign, care, education)?;
    Ok((tax - foreign - care - education).max(Money::ZERO))
}

#[rule(
    fact = SavingsCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 8880, line 12; Schedule 3 (Form 1040), line 4",
)]
fn savings_credit(
    credit: In<SavingsCreditBeforeLimit>,
    tax: In<TaxForSavingsCredit>,
) -> Eval<Money> {
    let (credit, tax) = read_all!(credit, tax)?;
    Ok(credit.min(tax))
}

#[rule(
    fact = needs::Form8880,
    scope = Return,
    years = 2023..,
    cite = "Form 8880, lines 7, 9 and 11; Instructions for Form 8880, Purpose of Form",
)]
fn needs_form_8880(credit: In<SavingsCredit>) -> Eval<bool> {
    Ok(credit.get()? != Money::ZERO)
}

pub const RULES: &[Rule] = &[
    IRA_SAVINGS,
    DEFERRALS_FOR_CREDIT,
    SAVINGS_FOR_CREDIT,
    SAVINGS_WITHDRAWALS,
    UNUSUAL_SAVINGS_WITHDRAWALS,
    SAVINGS_AFTER_WITHDRAWALS,
    PERSONS_SAVINGS_THAT_COUNT,
    SAVINGS_THAT_COUNT,
    SAVINGS_CREDIT_RATE,
    SAVINGS_CREDIT_BEFORE_LIMIT,
    TAX_FOR_SAVINGS_CREDIT,
    SAVINGS_CREDIT,
    NEEDS_FORM_8880,
];

#[cfg(test)]
mod tests;
