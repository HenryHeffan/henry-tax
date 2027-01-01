//! Notices situations that the other rules can't handle. `gaps` then stops the return.

use super::found::{
    BrieflyHeldDividends, ChildWithInvestmentIncome, ClaimedBySomeone,
    EmployerOverSocialSecurityLimit, ExcessDeferrals, ExcessSocialSecurity, ForeignTaxNeedsForm,
    KeptUpAHome, Nonresident, OtherStatus, SelfEmploymentTax, SpecialDividends, SpecialInterest,
    SpecialW2Box, SpecialW2Code, UnexplainedW2Amount, UnmentionedHsa, UnusualClaimedFiler,
};
use super::numbers::{
    BornAfterForUnder24, ChildInvestmentIncomeLimit, ElectiveDeferralLimit, ForeignTaxCreditLimit,
    SimpleDeferralLimit, SocialSecurityTaxLimit,
};
use super::{
    CapitalGain, IraDistributions, OrdinaryDividends, Pensions, TaxableBenefits, TaxableInterest,
    Unemployment, born_before_january_2, person, w2,
};
use crate::engine::{
    Eval, In, List, Money, Param, Person, Return, Rule, any_known, join, outcomes, read_all, rule,
};
use crate::facts::person::{
    BirthDate, CanBeClaimed, HadChurchPay, HadForeignGovernmentPay, NonresidentAlien,
};
use crate::facts::w2s::coded::{Amount, Code};
use crate::facts::w2s::other::Kind;
use crate::facts::{
    self, Box14Kind, DividendForms, FilingStatus, HadHsa, HasDependents, InterestForms,
    MarriedOrRecentlyWidowed, W2Code, W2s, dividend_forms, interest_forms, w2s,
};

#[rule(
    fact = OtherStatus,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Filing Status, and Head of Household, Tests 1 and 2",
)]
fn other_status(
    status: In<FilingStatus>,
    people: List<Person, BirthDate>,
    home: In<KeptUpAHome>,
    other: In<MarriedOrRecentlyWidowed>,
) -> Eval<bool> {
    let wrong_people = |expected| people.count().map(|count| count != expected);
    match status.get()? {
        FilingStatus::Single => wrong_people(1),
        FilingStatus::MarriedJoint => wrong_people(2),
        FilingStatus::HeadOfHousehold => {
            any_known([wrong_people(1), home.get().map(|yes| !yes), other.get()])
        }
        FilingStatus::MarriedSeparate | FilingStatus::SurvivingSpouse => Ok(true),
    }
}

#[rule(
    fact = ClaimedBySomeone,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, \"Someone can claim\"",
)]
fn claimed_by_someone(people: List<Person, CanBeClaimed>) -> Eval<bool> {
    people.any(CanBeClaimed, |yes| yes)
}

// Someone who can be claimed can only have dependents if whoever could claim them files just to get tax
// back. A couple can only be claimed if they do the same. Both are rare enough to stop.
#[rule(
    fact = UnusualClaimedFiler,
    scope = Return,
    years = 2023..,
    cite = "Publication 501, Dependent Taxpayer Test and Joint Return Test",
)]
fn unusual_claimed_filer(
    claimed: In<ClaimedBySomeone>,
    status: In<FilingStatus>,
    dependents: In<HasDependents>,
) -> Eval<bool> {
    if !claimed.get()? {
        return Ok(false);
    }
    any_known([
        status.get().map(|status| status != FilingStatus::Single),
        dependents.get(),
    ])
}

#[rule(
    fact = super::IsClaimed,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, \"Student Loan Interest Deduction\" and Schedule 3, line 3; \
            Instructions for Form 8880, Who Can Take This Credit",
)]
fn is_claimed(can_be: In<ClaimedBySomeone>, is: In<facts::IsClaimed>) -> Eval<bool> {
    Ok(can_be.get()? && is.get()?)
}

#[rule(
    fact = Nonresident,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Dual-Status Aliens",
)]
fn nonresident(people: List<Person, NonresidentAlien>) -> Eval<bool> {
    people.any(NonresidentAlien, |yes| yes)
}

#[rule(
    fact = SelfEmploymentTax,
    scope = Return,
    years = 2023..,
    cite = "Publication 517, Social Security Coverage; \
            Instructions for Schedule SE, U.S. Citizens Employed by Foreign Governments",
)]
fn self_employment_tax(
    church: List<Person, HadChurchPay>,
    foreign: List<Person, HadForeignGovernmentPay>,
) -> Eval<bool> {
    any_known([
        church.any(HadChurchPay, |yes| yes),
        foreign.any(HadForeignGovernmentPay, |yes| yes),
    ])
}

// Box 8 needs Form 4137, and a statutory employee Schedule C. Box 11 can mean that part of box 1
// belongs on a different line. Box 10 is in `care`.
#[rule(
    fact = SpecialW2Box,
    scope = Return,
    years = 2023..,
    cite = "Form W-2, Instructions for Employee, boxes 8, 11 and 13; \
            Instructions for Form 1040, line 1a",
)]
fn special_w2_box(
    tips: List<W2s, w2s::AllocatedTips>,
    plans: List<W2s, w2s::NonqualifiedPlans>,
    statutory: List<W2s, w2s::StatutoryEmployee>,
) -> Eval<bool> {
    any_known([
        tips.any(w2s::AllocatedTips, filled),
        plans.any(w2s::NonqualifiedPlans, filled),
        statutory.any(w2s::StatutoryEmployee, |yes| yes),
    ])
}

fn filled(amount: Money) -> bool {
    amount != Money::ZERO
}

#[rule(
    fact = SpecialW2Code,
    scope = Return,
    years = 2023..,
    cite = "Form W-2, Instructions for Employee, box 12; Notice 2017-67",
)]
// Code FF is only tax-free for months with minimum essential coverage, which we don't ask about.
fn special_w2_code(coded: List<w2s::Coded, Code>) -> Eval<bool> {
    use W2Code::{A, B, FF, H, II, K, M, N, Q, R, T, Z};
    coded.any(Code, |code| {
        matches!(code, A | B | FF | H | II | K | M | N | Q | R | T | Z)
    })
}

#[rule(
    fact = UnmentionedHsa,
    scope = Return,
    years = 2023..,
    cite = "Form W-2, Instructions for Employee, box 12, code W",
)]
fn unmentioned_hsa(any: In<HadHsa>, coded: List<w2s::Coded, Code>) -> Eval<bool> {
    if any.get()? {
        return Ok(false);
    }
    coded.any(Code, |code| code == W2Code::W)
}

#[rule(
    fact = UnexplainedW2Amount,
    scope = Return,
    years = 2023..,
    cite = "General Instructions for Forms W-2 and W-3, box 14",
)]
fn unexplained_w2_amount(other: List<w2s::Other, Kind>) -> Eval<bool> {
    other.any(Kind, |kind| kind == Box14Kind::SomethingElse)
}

// The sources disagree about section 457 plans, codes G and EE. Publication 525 counts them
// towards the overall limit, but the W-2 gives code G a limit of its own. Until that is settled we
// add everything together, which stops anyone who might be over.
// People over 50 may have a higher limit, which we don't work out. It stops them too.
#[rule(
    fact = person::OverDeferralLimit,
    scope = Person,
    years = 2023..,
    cite = "Form W-2, Instructions for Employee, box 12; \
            Publication 525, Overall limit on deferrals",
)]
fn over_deferral_limit(
    limit: Param<ElectiveDeferralLimit>,
    simple_limit: Param<SimpleDeferralLimit>,
    all: List<w2s::Coded, (Code, Amount)>,
    simple: List<w2s::Coded, (Code, Amount)>,
) -> Eval<bool> {
    use W2Code::{AA, BB, D, E, EE, F, G, S};
    let (limit, simple_limit) = read_all!(limit, simple_limit)?;
    let all = all.only(Code, |code| {
        matches!(code, D | E | F | G | S | AA | BB | EE)
    });
    let simple = simple.only(Code, |code| code == S);
    any_known([
        all.sum(Amount).map(|total| total > limit),
        simple.sum(Amount).map(|total| total > simple_limit),
    ])
}

#[rule(
    fact = ExcessDeferrals,
    scope = Return,
    years = 2023..,
    cite = "Publication 525, Overall limit on deferrals",
)]
fn excess_deferrals(people: List<Person, person::OverDeferralLimit>) -> Eval<bool> {
    people.any(person::OverDeferralLimit, |yes| yes)
}

outcomes! {
    facts::W2Code {
        A => SPECIAL_W2_CODE,
        B => SPECIAL_W2_CODE,
        C => "It is already in box 1.",
        D => OVER_DEFERRAL_LIMIT,
        E => OVER_DEFERRAL_LIMIT,
        F => OVER_DEFERRAL_LIMIT,
        G => OVER_DEFERRAL_LIMIT,
        H => SPECIAL_W2_CODE,
        J => "The form says it is for information only.",
        K => SPECIAL_W2_CODE,
        L => "The form says it isn't taxable.",
        M => SPECIAL_W2_CODE,
        N => SPECIAL_W2_CODE,
        P => "It is excluded from income, and isn't in box 1.",
        Q => SPECIAL_W2_CODE,
        R => SPECIAL_W2_CODE,
        S => OVER_DEFERRAL_LIMIT,
        T => SPECIAL_W2_CODE,
        V => "It is already in box 1.",
        W => UNMENTIONED_HSA,
        Y => "It isn't income until it is paid.",
        Z => SPECIAL_W2_CODE,
        AA => OVER_DEFERRAL_LIMIT,
        BB => OVER_DEFERRAL_LIMIT,
        DD => "The form says it isn't taxable.",
        EE => OVER_DEFERRAL_LIMIT,
        FF => SPECIAL_W2_CODE,
        GG => "It is already in box 1.",
        HH => "It isn't income until the deferral ends.",
        II => SPECIAL_W2_CODE,
    }
}

outcomes! {
    facts::Box14Kind {
        PublicPension414h => "It is left out of box 1. New York adds it back.",
        FlexibleBenefits125 => "It is left out of box 1. New York adds it back.",
        DisabilityInsurance => "It is part of the state tax that can be itemized.",
        FamilyLeaveInsurance => "It is part of the state tax that can be itemized.",
        UnionDues => "Only New York lets people deduct them.",
        TipsOrOvertime => "We ask about both separately, from 2025.",
        SomethingElse => UNEXPLAINED_W2_AMOUNT,
    }
}

#[rule(
    fact = SpecialInterest,
    scope = Return,
    years = 2023..,
    cite = "Form 1099-INT, Instructions for Recipient, boxes 5, 6 and 8 to 13",
)]
#[expect(clippy::too_many_arguments, reason = "one for each box")]
fn special_interest(
    expenses: List<InterestForms, interest_forms::InvestmentExpenses>,
    foreign_tax: List<InterestForms, interest_forms::ForeignTax>,
    exempt: List<InterestForms, interest_forms::TaxExemptInterest>,
    private: List<InterestForms, interest_forms::PrivateActivityInterest>,
    discount: List<InterestForms, interest_forms::MarketDiscount>,
    premium: List<InterestForms, interest_forms::BondPremium>,
    treasury_premium: List<InterestForms, interest_forms::TreasuryBondPremium>,
    exempt_premium: List<InterestForms, interest_forms::TaxExemptBondPremium>,
) -> Eval<bool> {
    any_known([
        expenses.any(interest_forms::InvestmentExpenses, filled),
        foreign_tax.any(interest_forms::ForeignTax, filled),
        exempt.any(interest_forms::TaxExemptInterest, filled),
        private.any(interest_forms::PrivateActivityInterest, filled),
        discount.any(interest_forms::MarketDiscount, filled),
        premium.any(interest_forms::BondPremium, filled),
        treasury_premium.any(interest_forms::TreasuryBondPremium, filled),
        exempt_premium.any(interest_forms::TaxExemptBondPremium, filled),
    ])
}

// Foreign stock or a share of a partnership counts even without an account, so everyone is asked.
#[rule(
    fact = super::found::LargeForeignAssets,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 8938 (Rev. November 2021), Reporting Thresholds Applying to Specified Individuals",
)]
fn large_foreign_assets(large: In<facts::HasLargeForeignAssets>) -> Eval<bool> {
    large.get()
}

// Boxes 2b to 2d need Schedule D, and boxes 9 and 10 are sales. Box 3 is taxed once it has paid back
// what the stock cost, and boxes 12 and 13 are interest that a state may tax.
#[rule(
    fact = SpecialDividends,
    scope = Return,
    years = 2023..,
    cite = "Form 1099-DIV, Instructions for Recipient, boxes 2b to 3, 6 and 9 to 13; \
            Instructions for Form 1040, line 7 (line 7a in 2025), Exception 1",
)]
#[expect(clippy::too_many_arguments, reason = "one for each box")]
fn special_dividends(
    section_1250: List<DividendForms, dividend_forms::Section1250Gain>,
    section_1202: List<DividendForms, dividend_forms::Section1202Gain>,
    collectibles: List<DividendForms, dividend_forms::CollectiblesGain>,
    nondividend: List<DividendForms, dividend_forms::Nondividend>,
    expenses: List<DividendForms, dividend_forms::InvestmentExpenses>,
    cash: List<DividendForms, dividend_forms::CashLiquidation>,
    noncash: List<DividendForms, dividend_forms::NoncashLiquidation>,
    exempt: List<DividendForms, dividend_forms::ExemptInterest>,
    private: List<DividendForms, dividend_forms::PrivateActivity>,
    ordinary: List<DividendForms, dividend_forms::Ordinary>,
    qualified: List<DividendForms, dividend_forms::Qualified>,
    reit: List<DividendForms, dividend_forms::Section199a>,
) -> Eval<bool> {
    // Boxes 1b and 5 are parts of box 1a, so more than that is a mistake.
    let ordinary = ordinary.sum(dividend_forms::Ordinary);
    let parts = join(
        qualified.sum(dividend_forms::Qualified),
        reit.sum(dividend_forms::Section199a),
    );
    any_known([
        join(ordinary, parts)
            .map(|(ordinary, (qualified, reit))| qualified > ordinary || reit > ordinary),
        section_1250.any(dividend_forms::Section1250Gain, filled),
        section_1202.any(dividend_forms::Section1202Gain, filled),
        collectibles.any(dividend_forms::CollectiblesGain, filled),
        nondividend.any(dividend_forms::Nondividend, filled),
        expenses.any(dividend_forms::InvestmentExpenses, filled),
        cash.any(dividend_forms::CashLiquidation, filled),
        noncash.any(dividend_forms::NoncashLiquidation, filled),
        exempt.any(dividend_forms::ExemptInterest, filled),
        private.any(dividend_forms::PrivateActivity, filled),
    ])
}

// Nobody else is asked how long they held their shares.
#[rule(
    fact = BrieflyHeldDividends,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 3a, Exception; \
            Instructions for Form 8995, Qualified REIT Dividends",
)]
fn briefly_held_dividends(
    qualified: List<DividendForms, dividend_forms::Qualified>,
    reit: List<DividendForms, dividend_forms::Section199a>,
    briefly: In<facts::HasBrieflyHeldDividends>,
) -> Eval<bool> {
    let some = any_known([
        qualified.any(dividend_forms::Qualified, filled),
        reit.any(dividend_forms::Section199a, filled),
    ])?;
    if !some {
        return Ok(false);
    }
    briefly.get()
}

// All of it is on a 1099-DIV, because foreign tax on interest stops the return.
#[rule(
    fact = ForeignTaxNeedsForm,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 3, line 1, Exception",
)]
fn foreign_tax_needs_form(
    limit: Param<ForeignTaxCreditLimit>,
    status: In<FilingStatus>,
    paid: List<DividendForms, dividend_forms::ForeignTax>,
    may_not_count: In<facts::ForeignTaxMayNotCount>,
) -> Eval<bool> {
    let paid = paid.sum(dividend_forms::ForeignTax)?;
    if paid == Money::ZERO {
        // Nobody else is asked about it.
        return Ok(false);
    }
    let (limit, status) = read_all!(limit, status)?;
    any_known([Ok(paid > limit(status)), may_not_count.get()])
}

// The tax also depends on school, support and living parents. We stop without asking.
#[rule(
    fact = ChildWithInvestmentIncome,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 16, \"Form 8615\"",
)]
#[expect(clippy::too_many_arguments, reason = "one for each kind of income")]
fn child_with_investment_income(
    year: Param<BornAfterForUnder24>,
    limit: Param<ChildInvestmentIncomeLimit>,
    interest: In<TaxableInterest>,
    dividends: In<OrdinaryDividends>,
    gains: In<CapitalGain>,
    iras: In<IraDistributions>,
    pensions: In<Pensions>,
    benefits: In<TaxableBenefits>,
    unemployment: In<Unemployment>,
    status: In<FilingStatus>,
    births: List<Person, BirthDate>,
) -> Eval<bool> {
    let (year, limit) = read_all!(year, limit)?;
    let grown = births.all(BirthDate, |born| born_before_january_2(born, year));
    let investments = read_all!(interest, dividends, gains)
        .map(|(interest, dividends, gains)| interest + dividends + gains);
    let payments = read_all!(iras, pensions, benefits, unemployment)
        .map(|(iras, pensions, benefits, unemployment)| iras + pensions + benefits + unemployment);
    let low =
        join(investments, payments).map(|(investments, payments)| investments + payments <= limit);
    // A child who files jointly with a spouse is left out.
    let joint = status.get().map(|s| s == FilingStatus::MarriedJoint);
    any_known([joint, grown, low]).map(|safe| !safe)
}

#[rule(
    fact = person::OverSocialSecurityLimit,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 3, line 11",
)]
fn over_social_security_limit(
    limit: Param<SocialSecurityTaxLimit>,
    withheld: List<W2s, w2s::SocialSecurityWithheld>,
) -> Eval<bool> {
    let limit = limit.get()?;
    let withheld = withheld.sum(w2s::SocialSecurityWithheld)?;
    Ok(withheld > limit)
}

#[rule(
    fact = w2::Employer,
    scope = W2s,
    years = 2023..,
    cite = "Form W-2, box b",
)]
fn w2_employer(number: In<w2s::EmployerEin>) -> Eval<String> {
    let number = number.get()?;
    Ok(number.chars().filter(char::is_ascii_digit).collect())
}

// Nobody is asked who the employers are unless too much was withheld in all.
#[rule(
    fact = person::EmployerOverSocialSecurityLimit,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 3, line 11",
)]
fn person_employer_over_limit(
    limit: Param<SocialSecurityTaxLimit>,
    over: In<person::OverSocialSecurityLimit>,
    forms: List<W2s, (w2::Employer, w2s::SocialSecurityWithheld)>,
) -> Eval<bool> {
    if !over.get()? {
        return Ok(false);
    }
    let limit = limit.get()?;
    let withheld = forms.by(w2::Employer).sum(w2s::SocialSecurityWithheld)?;
    Ok(withheld.into_values().any(|withheld| withheld > limit))
}

// The instructions measure it separately for each spouse.
#[rule(
    fact = ExcessSocialSecurity,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 3, line 11",
)]
fn excess_social_security(people: List<Person, person::OverSocialSecurityLimit>) -> Eval<bool> {
    people.any(person::OverSocialSecurityLimit, |yes| yes)
}

// The instructions don't say whether someone with another job can still claim the rest.
#[rule(
    fact = EmployerOverSocialSecurityLimit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 3, line 11",
)]
fn employer_over_social_security_limit(
    people: List<Person, person::EmployerOverSocialSecurityLimit>,
) -> Eval<bool> {
    people.any(person::EmployerOverSocialSecurityLimit, |yes| yes)
}

pub const RULES: &[Rule] = &[
    OTHER_STATUS,
    CLAIMED_BY_SOMEONE,
    UNUSUAL_CLAIMED_FILER,
    IS_CLAIMED,
    NONRESIDENT,
    SELF_EMPLOYMENT_TAX,
    SPECIAL_W2_BOX,
    SPECIAL_W2_CODE,
    UNMENTIONED_HSA,
    UNEXPLAINED_W2_AMOUNT,
    OVER_DEFERRAL_LIMIT,
    EXCESS_DEFERRALS,
    SPECIAL_INTEREST,
    LARGE_FOREIGN_ASSETS,
    SPECIAL_DIVIDENDS,
    BRIEFLY_HELD_DIVIDENDS,
    FOREIGN_TAX_NEEDS_FORM,
    CHILD_WITH_INVESTMENT_INCOME,
    OVER_SOCIAL_SECURITY_LIMIT,
    EXCESS_SOCIAL_SECURITY,
    EMPLOYER_OVER_SOCIAL_SECURITY_LIMIT,
    W2_EMPLOYER,
    PERSON_EMPLOYER_OVER_LIMIT,
];
