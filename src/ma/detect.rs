//! Notices situations that the other rules can't handle. `gaps` then stops the return.

use super::insurance::{HAS_PRIVATE_INSURANCE, INSURER};
use super::numbers::{
    BornBeforeFor65, BornBeforeForAdults, FamilyLeaveLimit, SurtaxThreshold, TaxRate,
};
use super::payments::WAGES_WITHHELD;
use super::{LimitedIncomeCredit, TaxAfterCredits, TaxableIncome, TaxedGains, found, person, w2};
use crate::engine::{
    Eval, In, List, Money, Param, Person, Return, RoundTo, Rounding, Rule, any_known, join,
    outcomes, read_all, rule,
};
use crate::facts::massachusetts_person::HealthInsurance;
use crate::facts::person::BirthDate;
use crate::facts::retirement_forms::{Code, Ira, MassachusettsSource as Source};
use crate::facts::w2s::{other, states};
use crate::facts::{
    self, Box14Kind, DividendForms, HealthInsurance as Insurance, InterestForms,
    MassachusettsSource, RetirementForms, State, UnemploymentForms, W2s, dividend_forms,
    interest_forms, massachusetts, retirement_forms, unemployment_forms, w2s,
};
use crate::us;
use crate::us::retirement::is_taxed;

fn filled(amount: Money) -> bool {
    amount != Money::ZERO
}

// Tax paid to another state can be a credit here. No place in Massachusetts has an income tax.
#[rule(
    fact = found::OtherState,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 30",
)]
fn other_state(
    wages: List<w2s::States, states::State>,
    retirement: List<retirement_forms::States, retirement_forms::states::State>,
    unemployment: List<UnemploymentForms, unemployment_forms::State>,
    local: List<RetirementForms, retirement_forms::LocalWithheld>,
) -> Eval<bool> {
    let elsewhere = |state| state != State::MA;
    any_known([
        wages.any(states::State, elsewhere),
        retirement.any(retirement_forms::states::State, elsewhere),
        unemployment.any(unemployment_forms::State, elsewhere),
        local.any(retirement_forms::LocalWithheld, filled),
    ])
}

// A W-2 without a state is taxed on its federal wages. A pension contribution on it may be to
// another state.
#[rule(
    fact = w2::UnclearWages,
    scope = W2s,
    years = 2023..,
    cite = "Form 1 Instructions, line 3, \
            and State or Local Employees Contributing to Pension Plans",
)]
fn unclear_wages_on_one(
    federal: In<w2s::Wages>,
    rows: List<w2s::States, states::State>,
    wages: List<w2s::States, (states::State, states::Wages)>,
    pensions: List<w2s::Other, (other::Kind, other::Amount)>,
) -> Eval<bool> {
    let massachusetts = |state| state == State::MA;
    let rows = rows.only(states::State, massachusetts).count();
    let pensions = pensions
        .only(other::Kind, |kind| kind == Box14Kind::PublicPension414h)
        .sum(other::Amount);
    let (rows, pensions) = join(rows, pensions)?;
    if rows == 0 {
        return Ok(filled(pensions));
    }
    let wages = wages.only(states::State, massachusetts).sum(states::Wages);
    let (federal, wages) = join(federal.get(), wages)?;
    Ok(wages != federal + pensions)
}

#[rule(
    fact = found::UnclearWages,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 3",
)]
fn unclear_wages(forms: List<W2s, w2::UnclearWages>) -> Eval<bool> {
    forms.any(w2::UnclearWages, |yes| yes)
}

// A government pension that was moved to an IRA isn't on the list of exempt pensions.
#[rule(
    fact = found::UnclearRetirement,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 4, and Schedule X, line 2",
)]
pub fn unclear_retirement(
    forms: List<RetirementForms, (Code, Source)>,
    iras: List<RetirementForms, (Code, Ira, Source)>,
) -> Eval<bool> {
    any_known([
        forms.only(Code, is_taxed).any(Source, |source| {
            source == MassachusettsSource::SomethingElse
        }),
        iras.only(Code, is_taxed)
            .only(Ira, |yes| yes)
            .any(Source, |source| {
                source == MassachusettsSource::GovernmentPension
            }),
    ])
}

// Massachusetts taxes interest on the bonds of other states.
#[rule(
    fact = found::TaxExemptInterest,
    scope = Return,
    years = 2023..,
    cite = "Schedule B, line 1; Form 1 Instructions, Schedule B, line 6a",
)]
fn tax_exempt_interest(
    interest: List<InterestForms, interest_forms::TaxExemptInterest>,
    dividends: List<DividendForms, dividend_forms::ExemptInterest>,
) -> Eval<bool> {
    any_known([
        interest.any(interest_forms::TaxExemptInterest, filled),
        dividends.any(dividend_forms::ExemptInterest, filled),
    ])
}

// Nobody without dividends is asked.
#[rule(
    fact = found::BondFundDividends,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Schedule B, line 6a",
)]
fn bond_fund_dividends(
    dividends: List<DividendForms, dividend_forms::Ordinary>,
    from_bonds: In<massachusetts::HasBondFundDividends>,
) -> Eval<bool> {
    if !dividends.any(dividend_forms::Ordinary, filled)? {
        return Ok(false);
    }
    from_bonds.get()
}

// These forms don't say which state it was for.
#[rule(
    fact = found::WithheldOnInvestments,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 38b",
)]
fn withheld_on_investments(
    interest: List<InterestForms, interest_forms::StateWithheld>,
    dividends: List<DividendForms, dividend_forms::StateWithheld>,
) -> Eval<bool> {
    any_known([
        interest.any(interest_forms::StateWithheld, filled),
        dividends.any(dividend_forms::StateWithheld, filled),
    ])
}

// "Age 65 or over before January 1" doesn't say whether that includes someone whose 65th birthday
// is on that day.
#[rule(
    fact = found::UnclearAge,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 2c",
)]
fn unclear_age(year: Param<BornBeforeFor65>, births: List<Person, BirthDate>) -> Eval<bool> {
    let year = year.get()?;
    births.any(BirthDate, |born| {
        (u32::from(born.year()), born.month(), born.day()) == (year, 1, 1)
    })
}

// The rules for health insurance start some months after someone turns 18.
#[rule(
    fact = found::YoungFiler,
    scope = Return,
    years = 2023..,
    cite = "Schedule HC Instructions, Special Circumstances, Turning 18",
)]
fn young_filer(year: Param<BornBeforeForAdults>, births: List<Person, BirthDate>) -> Eval<bool> {
    let year = year.get()?;
    births.any(BirthDate, |born| u32::from(born.year()) >= year)
}

#[rule(
    fact = found::NotInsuredAllYear,
    scope = Return,
    years = 2023..,
    cite = "Schedule HC Instructions, lines 3 and 5; Form 1 Instructions, line 35",
)]
fn not_insured_all_year(people: List<Person, HealthInsurance>) -> Eval<bool> {
    people.any(HealthInsurance, |kind| kind == Insurance::NotAllYear)
}

// The form asks about each kind. We only ask for one.
#[rule(
    fact = found::MixedInsurance,
    scope = Return,
    years = 2023..,
    cite = "Schedule HC Instructions, line 4",
)]
fn mixed_insurance(people: List<Person, HealthInsurance>) -> Eval<bool> {
    people.any(HealthInsurance, |kind| kind == Insurance::Several)
}

// An employer that took too much by itself gives it back.
#[rule(
    fact = person::OverpaidFamilyLeave,
    scope = Person,
    years = 2023..,
    cite = "Form 1 Instructions, line 49",
)]
fn one_overpaid_family_leave(
    limit: Param<FamilyLeaveLimit>,
    jobs: List<W2s, w2s::Wages>,
    paid: List<w2s::Other, (other::Kind, other::Amount)>,
) -> Eval<bool> {
    let limit = limit.get()?;
    if jobs.count()? < 2 {
        return Ok(false);
    }
    let paid = paid
        .only(other::Kind, |kind| kind == Box14Kind::FamilyLeaveInsurance)
        .sum(other::Amount)?;
    Ok(paid > limit)
}

#[rule(
    fact = found::OverpaidFamilyLeave,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 49",
)]
fn overpaid_family_leave(people: List<Person, person::OverpaidFamilyLeave>) -> Eval<bool> {
    people.any(person::OverpaidFamilyLeave, |yes| yes)
}

// Nobody who gave no things is asked.
#[rule(
    fact = found::GaveOtherThings,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Schedule Y, line 9c",
)]
fn gave_other_things(
    things: In<us::GiftsOfThings>,
    other: In<massachusetts::GaveOtherThings>,
) -> Eval<bool> {
    if !filled(things.get()?) {
        return Ok(false);
    }
    other.get()
}

#[rule(
    fact = found::Surtax,
    scope = Return,
    years = 2023..,
    cite = "Schedule 4% Surtax, lines 1 to 5",
)]
fn surtax(
    threshold: Param<SurtaxThreshold>,
    income: In<TaxableIncome>,
    gains: In<TaxedGains>,
) -> Eval<bool> {
    let (threshold, income, gains) = read_all!(threshold, income, gains)?;
    Ok(income + gains > threshold)
}

// People can choose to itemize when it is the smaller deduction. The medical costs then save at most the
// tax rate on them, and no more than all of the tax. They first use up the Limited Income Credit, which
// lowers the tax to an amount that doesn't depend on exemptions.
#[rule(
    fact = found::ItemizingMightHelp,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 2e, Medical/Dental Expenses, and line 29, Limited Income Credit; \
            Schedule A (Form 1040), line 18",
)]
fn itemizing_might_help(
    rate: Param<TaxRate>,
    itemizes: In<us::Itemizes>,
    medical: In<us::MedicalDeduction>,
    cost: In<us::CostOfItemizing>,
    limited: In<LimitedIncomeCredit>,
    tax: In<TaxAfterCredits>,
) -> Eval<bool> {
    let (rate, itemizes, medical) = read_all!(rate, itemizes, medical)?;
    if itemizes || medical == Money::ZERO {
        return Ok(false);
    }
    let (cost, limited, tax) = read_all!(cost, limited, tax)?;
    let saves = (medical * rate).round(RoundTo::Cent, Rounding::HalfUp) - limited;
    Ok(saves.min(tax) > cost)
}

// Nobody is asked unless someone is old enough. It also depends on total income and the home's
// value. We stop without asking.
#[rule(
    fact = found::SeniorCredit,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 44, Senior Circuit Breaker Credit; Schedule CB",
)]
fn senior_credit(
    people: List<Person, person::IsOver65>,
    costs: In<massachusetts::HasHighHousingCosts>,
) -> Eval<bool> {
    if !people.any(person::IsOver65, |yes| yes)? {
        return Ok(false);
    }
    costs.get()
}

outcomes! {
    facts::State {
        AL => OTHER_STATE,
        AK => OTHER_STATE,
        AZ => OTHER_STATE,
        AR => OTHER_STATE,
        CA => OTHER_STATE,
        CO => OTHER_STATE,
        CT => OTHER_STATE,
        DE => OTHER_STATE,
        DC => OTHER_STATE,
        FL => OTHER_STATE,
        GA => OTHER_STATE,
        HI => OTHER_STATE,
        ID => OTHER_STATE,
        IL => OTHER_STATE,
        IN => OTHER_STATE,
        IA => OTHER_STATE,
        KS => OTHER_STATE,
        KY => OTHER_STATE,
        LA => OTHER_STATE,
        ME => OTHER_STATE,
        MD => OTHER_STATE,
        MA => WAGES_WITHHELD,
        MI => OTHER_STATE,
        MN => OTHER_STATE,
        MS => OTHER_STATE,
        MO => OTHER_STATE,
        MT => OTHER_STATE,
        NE => OTHER_STATE,
        NV => OTHER_STATE,
        NH => OTHER_STATE,
        NJ => OTHER_STATE,
        NM => OTHER_STATE,
        NY => OTHER_STATE,
        NC => OTHER_STATE,
        ND => OTHER_STATE,
        OH => OTHER_STATE,
        OK => OTHER_STATE,
        OR => OTHER_STATE,
        PA => OTHER_STATE,
        RI => OTHER_STATE,
        SC => OTHER_STATE,
        SD => OTHER_STATE,
        TN => OTHER_STATE,
        TX => OTHER_STATE,
        UT => OTHER_STATE,
        VT => OTHER_STATE,
        VA => OTHER_STATE,
        WA => OTHER_STATE,
        WV => OTHER_STATE,
        WI => OTHER_STATE,
        WY => OTHER_STATE,
    }
}

outcomes! {
    facts::HealthInsurance {
        Private => HAS_PRIVATE_INSURANCE,
        TwoPrivate => HAS_PRIVATE_INSURANCE,
        MassHealth => "A box to mark on Schedule HC.",
        Medicare => "A box to mark on Schedule HC.",
        Military => "A box to mark on Schedule HC.",
        OtherProgram => INSURER,
        Several => MIXED_INSURANCE,
        NotAllYear => NOT_INSURED_ALL_YEAR,
    }
}

outcomes! {
    facts::Box14Kind {
        PublicPension414h => UNCLEAR_WAGES_ON_ONE,
        FlexibleBenefits125 => "Massachusetts doesn't tax it either.",
        DisabilityInsurance => "Massachusetts has no deduction for it.",
        FamilyLeaveInsurance => ONE_OVERPAID_FAMILY_LEAVE,
        UnionDues => "Massachusetts has no deduction for them.",
        SomethingElse => "The federal return stops for it.",
    }
}

pub const RULES: &[Rule] = &[
    OTHER_STATE,
    UNCLEAR_WAGES_ON_ONE,
    UNCLEAR_WAGES,
    UNCLEAR_RETIREMENT,
    TAX_EXEMPT_INTEREST,
    BOND_FUND_DIVIDENDS,
    WITHHELD_ON_INVESTMENTS,
    UNCLEAR_AGE,
    YOUNG_FILER,
    NOT_INSURED_ALL_YEAR,
    MIXED_INSURANCE,
    ONE_OVERPAID_FAMILY_LEAVE,
    OVERPAID_FAMILY_LEAVE,
    GAVE_OTHER_THINGS,
    SURTAX,
    ITEMIZING_MIGHT_HELP,
    SENIOR_CREDIT,
];
