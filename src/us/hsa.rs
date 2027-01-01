//! Health savings accounts: the deduction for money put in, and Form 8889.
//!
//! Only for people with the same coverage all year, who are within the limit and spent what they took
//! out on medical care. Then the deduction is what they put in, and nothing taken out is taxed.

use super::numbers::{
    BornBeforeYearFor55, HsaEvenShare, HsaLimitForFamily, HsaLimitForOnePerson, HsaMoreAt55,
};
use super::unhandled::{UnmentionedHsa, UnusualHsa};
use super::{FamilyHsa, HsaDeduction, HsaNeeded, PeopleWithHsa, found, person};
use crate::engine::{
    Eval, In, List, Money, Param, Person, Return, RoundTo, Rounding, Rule, any_known, join,
    outcomes, read_all, rule,
};
use crate::facts::person::{self as facts_person, BirthDate};
use crate::facts::w2s::coded::{Amount, Code};
use crate::facts::{FilingStatus, HadHsa, HsaCoverage, W2Code, w2s};

#[rule(
    fact = person::HsaContributions,
    scope = Person,
    years = 2023..,
    cite = "Form 8889, line 2",
)]
fn hsa_contributions(any: In<HadHsa>, amount: In<facts_person::HsaContributions>) -> Eval<Money> {
    if !any.get()? {
        return Ok(Money::ZERO);
    }
    Ok(amount.get()?.round(RoundTo::Dollar, Rounding::HalfUp))
}

// What people put in through their pay counts as the employer's, and is already left out of box 1.
#[rule(
    fact = person::EmployerHsa,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 8889, line 9; Form W-2, box 12, code W",
)]
fn employer_hsa(coded: List<w2s::Coded, (Code, Amount)>) -> Eval<Money> {
    let total = coded.only(Code, |code| code == W2Code::W).sum(Amount)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = person::HsaWithdrawals,
    scope = Person,
    years = 2023..,
    cite = "Form 8889, line 14a",
)]
fn hsa_withdrawals(any: In<HadHsa>, amount: In<facts_person::HsaWithdrawals>) -> Eval<Money> {
    if !any.get()? {
        return Ok(Money::ZERO);
    }
    Ok(amount.get()?.round(RoundTo::Dollar, Rounding::HalfUp))
}

// A W-2 with the code stops the return when the answer was no. This is to the cent, because rounding both amounts could put someone at the limit over it.
#[rule(
    fact = person::HsaPutIn,
    scope = Person,
    years = 2023..,
    cite = "Form 8889, lines 2 and 9",
)]
fn hsa_put_in(
    any: In<HadHsa>,
    amount: In<facts_person::HsaContributions>,
    coded: List<w2s::Coded, (Code, Amount)>,
) -> Eval<Money> {
    if !any.get()? {
        return Ok(Money::ZERO);
    }
    let employer = coded.only(Code, |code| code == W2Code::W).sum(Amount);
    let (own, employer) = join(amount.get(), employer)?;
    Ok(own + employer)
}

#[rule(
    fact = person::HasHsa,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 8889, Who Must File",
)]
fn has_hsa(put_in: In<person::HsaPutIn>, taken_out: In<person::HsaWithdrawals>) -> Eval<bool> {
    any_known([
        put_in.get().map(|amount| amount != Money::ZERO),
        taken_out.get().map(|amount| amount != Money::ZERO),
    ])
}

#[rule(
    fact = PeopleWithHsa,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8889, How To Complete Part I",
)]
fn people_with_hsa(people: List<Person, person::HasHsa>) -> Eval<u32> {
    let count = people.only(person::HasHsa, |yes| yes).count()?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

#[rule(
    fact = person::OwnFamilyPlan,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 8889, line 1",
)]
fn own_family_plan(
    put_in: In<person::HsaPutIn>,
    coverage: In<facts_person::HsaCoverage>,
) -> Eval<bool> {
    if put_in.get()? == Money::ZERO {
        return Ok(false);
    }
    Ok(coverage.get()? == HsaCoverage::Family)
}

// When either spouse has a plan for a family, both count as having only that one.
#[rule(
    fact = FamilyHsa,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8889, How To Complete Part I",
)]
fn family_hsa(people: List<Person, person::OwnFamilyPlan>) -> Eval<bool> {
    people.any(person::OwnFamilyPlan, |yes| yes)
}

#[rule(
    fact = person::FamilyHsa,
    scope = Person,
    years = 2023..,
    cite = "Form 8889, line 1",
)]
fn person_family_hsa(put_in: In<person::HsaPutIn>, family: In<FamilyHsa>) -> Eval<bool> {
    if put_in.get()? == Money::ZERO {
        return Ok(false);
    }
    family.get()
}

#[rule(
    fact = person::SelfOnlyHsa,
    scope = Person,
    years = 2023..,
    cite = "Form 8889, line 1",
)]
fn self_only_hsa(put_in: In<person::HsaPutIn>, family: In<FamilyHsa>) -> Eval<bool> {
    if put_in.get()? == Money::ZERO {
        return Ok(false);
    }
    Ok(!family.get()?)
}

#[rule(
    fact = person::HsaMoreForAge,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 8889, Figuring Your HSA Deduction, Note",
)]
fn hsa_more_for_age(
    more: Param<HsaMoreAt55>,
    before: Param<BornBeforeYearFor55>,
    put_in: In<person::HsaPutIn>,
    birth: In<BirthDate>,
) -> Eval<Money> {
    if put_in.get()? == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let (more, before, birth) = read_all!(more, before, birth)?;
    Ok(if u32::from(birth.year()) < before {
        more
    } else {
        Money::ZERO
    })
}

// Someone married with a family plan has a line of its own for the extra amount.
#[rule(
    fact = person::HsaMoreOnLine7,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 8889, lines 3 and 7",
)]
fn hsa_more_on_line_7(
    more: In<person::HsaMoreForAge>,
    status: In<FilingStatus>,
    family: In<person::FamilyHsa>,
) -> Eval<Money> {
    let (more, status, family) = read_all!(more, status, family)?;
    Ok(if status == FilingStatus::MarriedJoint && family {
        more
    } else {
        Money::ZERO
    })
}

#[rule(
    fact = person::HsaLimitForCoverage,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 8889, line 3",
)]
fn hsa_limit_for_coverage(
    one: Param<HsaLimitForOnePerson>,
    for_family: Param<HsaLimitForFamily>,
    put_in: In<person::HsaPutIn>,
    family: In<person::FamilyHsa>,
    more: In<person::HsaMoreForAge>,
    on_line_7: In<person::HsaMoreOnLine7>,
    unusual: In<UnusualHsa>,
) -> Eval<Money> {
    if put_in.get()? == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let (one, for_family, family, more, on_line_7, _) =
        read_all!(one, for_family, family, more, on_line_7, unusual)?;
    Ok(if family { for_family } else { one } + more - on_line_7)
}

#[rule(
    fact = person::HsaNeeded,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 8889, line 6",
)]
fn person_hsa_needed(
    put_in: In<person::HsaPutIn>,
    on_line_7: In<person::HsaMoreOnLine7>,
) -> Eval<Money> {
    let (put_in, on_line_7) = read_all!(put_in, on_line_7)?;
    Ok((put_in - on_line_7).max(Money::ZERO))
}

#[rule(
    fact = HsaNeeded,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8889, line 6",
)]
fn hsa_needed(people: List<Person, person::HsaNeeded>) -> Eval<Money> {
    people.sum(person::HsaNeeded)
}

// A couple can share one family limit however they agree to. We split it in half, unless one of them
// needs more than that and the other doesn't.
#[rule(
    fact = person::HsaShare,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 8889, line 6",
)]
fn hsa_share(
    half: Param<HsaEvenShare>,
    limit: In<person::HsaLimitForCoverage>,
    status: In<FilingStatus>,
    family: In<person::FamilyHsa>,
    people: In<PeopleWithHsa>,
    own: In<person::HsaNeeded>,
    all: In<HsaNeeded>,
) -> Eval<Money> {
    let limit = limit.get()?;
    if limit == Money::ZERO {
        return Ok(Money::ZERO);
    }
    let (half, status, family, people) = read_all!(half, status, family, people)?;
    if status != FilingStatus::MarriedJoint || !family || people < 2 {
        return Ok(limit);
    }
    let (own, all) = read_all!(own, all)?;
    let half = (limit * half).round(RoundTo::Dollar, Rounding::Down);
    let other = (all - own).round(RoundTo::Dollar, Rounding::HalfUp);
    let own = own.round(RoundTo::Dollar, Rounding::HalfUp);
    Ok(if other > half {
        (limit - other).max(Money::ZERO)
    } else {
        half.max(own.min(limit))
    })
}

#[rule(
    fact = person::HsaLimit,
    scope = Person,
    years = 2023..,
    cite = "Form 8889, line 8",
)]
fn hsa_limit(share: In<person::HsaShare>, on_line_7: In<person::HsaMoreOnLine7>) -> Eval<Money> {
    let (share, on_line_7) = read_all!(share, on_line_7)?;
    Ok(share + on_line_7)
}

#[rule(
    fact = person::HsaLimitLeft,
    scope = Person,
    years = 2023..,
    cite = "Form 8889, line 12",
)]
fn hsa_limit_left(limit: In<person::HsaLimit>, employer: In<person::EmployerHsa>) -> Eval<Money> {
    let (limit, employer) = read_all!(limit, employer)?;
    Ok((limit - employer).max(Money::ZERO))
}

#[rule(
    fact = person::HsaDeduction,
    scope = Person,
    years = 2023..,
    cite = "Form 8889, line 13",
)]
fn person_hsa_deduction(
    amount: In<person::HsaContributions>,
    left: In<person::HsaLimitLeft>,
) -> Eval<Money> {
    let amount = amount.get()?;
    if amount == Money::ZERO {
        return Ok(Money::ZERO);
    }
    Ok(amount.min(left.get()?))
}

// It is known even when too much went in. What isn't known then is the income, because an employer's
// extra money can be taxed, and the tax on the rest.
#[rule(
    fact = HsaDeduction,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8889, How To Complete Part I; Schedule 1 (Form 1040), line 13",
)]
fn hsa_deduction(
    people: List<Person, person::HsaDeduction>,
    unusual: In<UnusualHsa>,
    unmentioned: In<UnmentionedHsa>,
) -> Eval<Money> {
    read_all!(unusual, unmentioned)?;
    people.sum(person::HsaDeduction)
}

// Tax can be due on an earlier year's money when none moved this year, so everyone who says yes is asked.
// The instructions don't say whether someone who turns 55 on January 1 counts as 55 the day before.
#[rule(
    fact = person::UnusualHsa,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 8889, lines 3, 4, 9, 10, 13 and 14 to 20",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each thing that would need more of the form"
)]
fn person_unusual_hsa(
    before: Param<BornBeforeYearFor55>,
    any: In<HadHsa>,
    put_in: In<person::HsaPutIn>,
    birth: In<BirthDate>,
    coverage: In<facts_person::HsaCoverage>,
    taken_out: In<person::HsaWithdrawals>,
    medical: In<facts_person::HsaOnlyForMedical>,
    unusual: In<facts_person::HasUnusualHsa>,
    claimed: In<facts_person::CanBeClaimed>,
) -> Eval<bool> {
    if !any.get()? {
        return Ok(false);
    }
    let contributor = put_in.get().and_then(|put_in| {
        if put_in == Money::ZERO {
            return Ok(false);
        }
        any_known([
            claimed.get(),
            coverage
                .get()
                .map(|coverage| coverage == HsaCoverage::Other),
            read_all!(before, birth).map(|(before, birth)| {
                u32::from(birth.year()) == before && birth.month() == 1 && birth.day() == 1
            }),
        ])
    });
    let spender = taken_out.get().and_then(|amount| {
        if amount == Money::ZERO {
            return Ok(false);
        }
        medical.get().map(|only| !only)
    });
    any_known([contributor, spender, unusual.get()])
}

#[rule(
    fact = found::UnusualHsa,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8889, lines 3, 4, 9, 10, 13 and 14 to 20",
)]
fn unusual_hsa(people: List<Person, person::UnusualHsa>) -> Eval<bool> {
    people.any(person::UnusualHsa, |yes| yes)
}

// A couple with a family plan is over it together. This is to the cent, because rounding each share could
// put a couple at the limit over it.
#[rule(
    fact = person::ExcessHsa,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 8889, line 13, Excess Contributions You Make and Excess Employer Contributions",
)]
fn person_excess_hsa(
    put_in: In<person::HsaPutIn>,
    status: In<FilingStatus>,
    family: In<person::FamilyHsa>,
    needed: In<HsaNeeded>,
    limit: In<person::HsaLimitForCoverage>,
) -> Eval<bool> {
    let put_in = put_in.get()?;
    if put_in == Money::ZERO {
        return Ok(false);
    }
    let (status, family, limit) = read_all!(status, family, limit)?;
    Ok(if status == FilingStatus::MarriedJoint && family {
        needed.get()? > limit
    } else {
        put_in > limit
    })
}

#[rule(
    fact = found::ExcessHsa,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8889, line 13, Excess Contributions You Make and Excess Employer Contributions",
)]
fn excess_hsa(people: List<Person, person::ExcessHsa>) -> Eval<bool> {
    people.any(person::ExcessHsa, |yes| yes)
}

outcomes! {
    crate::facts::HsaCoverage {
        JustMe => "It is the usual kind, with the lower limit.",
        Family => OWN_FAMILY_PLAN,
        Other => PERSON_UNUSUAL_HSA,
    }
}

pub const RULES: &[Rule] = &[
    HSA_CONTRIBUTIONS,
    EMPLOYER_HSA,
    HSA_WITHDRAWALS,
    HSA_PUT_IN,
    HAS_HSA,
    PEOPLE_WITH_HSA,
    OWN_FAMILY_PLAN,
    FAMILY_HSA,
    PERSON_FAMILY_HSA,
    SELF_ONLY_HSA,
    HSA_MORE_FOR_AGE,
    HSA_MORE_ON_LINE_7,
    HSA_LIMIT_FOR_COVERAGE,
    PERSON_HSA_NEEDED,
    HSA_NEEDED,
    HSA_SHARE,
    HSA_LIMIT,
    HSA_LIMIT_LEFT,
    PERSON_HSA_DEDUCTION,
    HSA_DEDUCTION,
    PERSON_UNUSUAL_HSA,
    UNUSUAL_HSA,
    PERSON_EXCESS_HSA,
    EXCESS_HSA,
];

#[cfg(test)]
mod tests;
