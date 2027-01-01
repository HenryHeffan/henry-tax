//! Notices situations that the other rules can't handle. `gaps` then stops the return.

use super::found::{
    AddedBack, BondDividendsOverTotal, BondFundDividends, MixedCityResidence, MobilityTax,
    NotResidentAllYear, OtherState, PartYearCityResident, PossibleCityResident, WithheldOn1099s,
    Yonkers,
};
use super::numbers::{CityResidentDays, MobilityTaxLimit};
use super::payments::{CITY_WITHHELD, STATE_WITHHELD};
use super::{DaysInCity, HasCityLivingQuarters, other_states, person};
use crate::engine::{
    Eval, In, List, Money, Param, Person, Return, Rule, all_known, any_known, join, outcomes,
    read_all, rule,
};
use crate::facts::new_york_person::{CityResidence, HadYonkersTies, SelfEmployedNearCity};
use crate::facts::person::HomeState;
use crate::facts::w2s::{localities, other};
use crate::facts::{
    self, Box14Kind, DividendForms, InterestForms, RetirementForms, State, TaxPlace,
    UnemploymentForms, dividend_forms, interest_forms, retirement_forms, unemployment_forms, w2s,
};
use crate::us;

#[rule(
    fact = NotResidentAllYear,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, Who must file",
)]
fn not_resident_all_year(people: List<Person, HomeState>) -> Eval<bool> {
    people.any(HomeState, |state| state != facts::HomeState::NY)
}

#[rule(
    fact = PartYearCityResident,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 50",
)]
fn part_year_city_resident(people: List<Person, CityResidence>) -> Eval<bool> {
    people.any(CityResidence, |city| {
        city == facts::CityResidence::PartOfYear
    })
}

// It takes a permanent place of abode for substantially all of the year, and enough days in the
// city. We stop for any living quarters, without asking more.
#[rule(
    fact = PossibleCityResident,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, Item E and the definition of Resident",
)]
fn possible_city_resident(
    quarters: In<HasCityLivingQuarters>,
    days: In<DaysInCity>,
    enough: Param<CityResidentDays>,
) -> Eval<bool> {
    // A home that their spouse has counts too, so it doesn't matter whose it was.
    let (quarters, days, enough) = read_all!(quarters, days, enough)?;
    Ok(quarters && days >= enough)
}

// The city resident then works out their share on another form.
#[rule(
    fact = MixedCityResidence,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 47a, Joint returns",
)]
fn mixed_city_residence(
    residents: List<Person, CityResidence>,
    others: List<Person, CityResidence>,
) -> Eval<bool> {
    all_known([
        residents.any(CityResidence, |city| city == facts::CityResidence::AllYear),
        others.any(CityResidence, |city| city != facts::CityResidence::AllYear),
    ])
}

#[rule(
    fact = Yonkers,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, lines 55 to 57 and 74",
)]
fn yonkers(
    people: List<Person, HadYonkersTies>,
    rows: List<w2s::Localities, localities::Place>,
) -> Eval<bool> {
    any_known([
        people.any(HadYonkersTies, |yes| yes),
        rows.any(localities::Place, |place| place == TaxPlace::Yonkers),
    ])
}

// Tax paid to another state can be a credit here. `resident_credit` has the one for pay,
// when it is simple.
#[rule(
    fact = OtherState,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 41",
)]
fn other_state(
    pay: In<other_states::IsUnusual>,
    retirement: List<retirement_forms::States, retirement_forms::states::State>,
    unemployment: List<UnemploymentForms, unemployment_forms::State>,
) -> Eval<bool> {
    let elsewhere = |state| state != State::NY;
    any_known([
        pay.get(),
        retirement.any(retirement_forms::states::State, elsewhere),
        unemployment.any(unemployment_forms::State, elsewhere),
    ])
}

#[rule(
    fact = AddedBack,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 21; \
            Instructions for Form IT-225, A-101",
)]
fn added_back(rows: List<w2s::Other, other::Kind>) -> Eval<bool> {
    rows.any(other::Kind, |kind| {
        matches!(
            kind,
            Box14Kind::PublicPension414h | Box14Kind::FlexibleBenefits125
        )
    })
}

// Nobody without dividends is asked.
#[rule(
    fact = BondFundDividends,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 28",
)]
fn bond_fund_dividends(
    dividends: List<DividendForms, dividend_forms::Ordinary>,
    from_bonds: In<facts::new_york::HasBondFundDividends>,
) -> Eval<bool> {
    if !dividends.any(dividend_forms::Ordinary, |amount| amount != Money::ZERO)? {
        return Ok(false);
    }
    from_bonds.get()
}

#[rule(
    fact = BondDividendsOverTotal,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 28",
)]
fn bond_dividends_over_total(
    any: In<BondFundDividends>,
    dividends: List<DividendForms, dividend_forms::Ordinary>,
    from_bonds: In<facts::new_york::BondFundDividends>,
) -> Eval<bool> {
    if !any.get()? {
        return Ok(false);
    }
    let (dividends, from_bonds) = join(dividends.sum(dividend_forms::Ordinary), from_bonds.get())?;
    Ok(from_bonds > dividends)
}

#[rule(
    fact = WithheldOn1099s,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, lines 72 to 74",
)]
fn withheld_on_1099s(
    interest: List<InterestForms, interest_forms::StateWithheld>,
    dividends: List<DividendForms, dividend_forms::StateWithheld>,
    retirement: List<RetirementForms, retirement_forms::LocalWithheld>,
) -> Eval<bool> {
    let filled = |amount: Money| amount != Money::ZERO;
    any_known([
        interest.any(interest_forms::StateWithheld, filled),
        dividends.any(dividend_forms::StateWithheld, filled),
        retirement.any(retirement_forms::LocalWithheld, filled),
    ])
}

outcomes! {
    facts::HomeState {
        NY => "This is the state whose return the rules here prepare.",
        AL => NOT_RESIDENT_ALL_YEAR,
        AK => NOT_RESIDENT_ALL_YEAR,
        AZ => NOT_RESIDENT_ALL_YEAR,
        AR => NOT_RESIDENT_ALL_YEAR,
        CA => NOT_RESIDENT_ALL_YEAR,
        CO => NOT_RESIDENT_ALL_YEAR,
        CT => NOT_RESIDENT_ALL_YEAR,
        DE => NOT_RESIDENT_ALL_YEAR,
        DC => NOT_RESIDENT_ALL_YEAR,
        FL => NOT_RESIDENT_ALL_YEAR,
        GA => NOT_RESIDENT_ALL_YEAR,
        HI => NOT_RESIDENT_ALL_YEAR,
        ID => NOT_RESIDENT_ALL_YEAR,
        IL => NOT_RESIDENT_ALL_YEAR,
        IN => NOT_RESIDENT_ALL_YEAR,
        IA => NOT_RESIDENT_ALL_YEAR,
        KS => NOT_RESIDENT_ALL_YEAR,
        KY => NOT_RESIDENT_ALL_YEAR,
        LA => NOT_RESIDENT_ALL_YEAR,
        ME => NOT_RESIDENT_ALL_YEAR,
        MD => NOT_RESIDENT_ALL_YEAR,
        MA => NOT_RESIDENT_ALL_YEAR,
        MI => NOT_RESIDENT_ALL_YEAR,
        MN => NOT_RESIDENT_ALL_YEAR,
        MS => NOT_RESIDENT_ALL_YEAR,
        MO => NOT_RESIDENT_ALL_YEAR,
        MT => NOT_RESIDENT_ALL_YEAR,
        NE => NOT_RESIDENT_ALL_YEAR,
        NV => NOT_RESIDENT_ALL_YEAR,
        NH => NOT_RESIDENT_ALL_YEAR,
        NJ => NOT_RESIDENT_ALL_YEAR,
        NM => NOT_RESIDENT_ALL_YEAR,
        NC => NOT_RESIDENT_ALL_YEAR,
        ND => NOT_RESIDENT_ALL_YEAR,
        OH => NOT_RESIDENT_ALL_YEAR,
        OK => NOT_RESIDENT_ALL_YEAR,
        OR => NOT_RESIDENT_ALL_YEAR,
        PA => NOT_RESIDENT_ALL_YEAR,
        RI => NOT_RESIDENT_ALL_YEAR,
        SC => NOT_RESIDENT_ALL_YEAR,
        SD => NOT_RESIDENT_ALL_YEAR,
        TN => NOT_RESIDENT_ALL_YEAR,
        TX => NOT_RESIDENT_ALL_YEAR,
        UT => NOT_RESIDENT_ALL_YEAR,
        VT => NOT_RESIDENT_ALL_YEAR,
        VA => NOT_RESIDENT_ALL_YEAR,
        WA => NOT_RESIDENT_ALL_YEAR,
        WV => NOT_RESIDENT_ALL_YEAR,
        WI => NOT_RESIDENT_ALL_YEAR,
        WY => NOT_RESIDENT_ALL_YEAR,
        MoreThanOne => NOT_RESIDENT_ALL_YEAR,
        NoState => NOT_RESIDENT_ALL_YEAR,
    }
}

outcomes! {
    facts::CityResidence {
        AllYear => "The city's tax and credits are worked out for them.",
        PartOfYear => PART_YEAR_CITY_RESIDENT,
        No => "They may be one anyway. That depends on living quarters and days in the city, which are asked about next.",
    }
}

outcomes! {
    facts::State {
        NY => STATE_WITHHELD,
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
        MA => OTHER_STATE,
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
    facts::TaxPlace {
        NewYorkCity => CITY_WITHHELD,
        Yonkers => YONKERS,
        SomewhereElse => "New York has no part in it. If it is in another state, that state's row stops the return.",
    }
}

// Nobody who earned too little for the tax is asked where they worked. The limit is for each zone, so
// someone who worked in both, or partly outside, may not owe it, but they stop too.
#[rule(
    fact = person::OwesMobilityTax,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form IT-201, lines 54a through 54e",
)]
fn owes_mobility_tax(
    limit: Param<MobilityTaxLimit>,
    earnings: In<us::person::TaxedSelfEmployment>,
    near_city: In<SelfEmployedNearCity>,
) -> Eval<bool> {
    let (limit, earnings) = read_all!(limit, earnings)?;
    if earnings <= limit {
        return Ok(false);
    }
    near_city.get()
}

#[rule(
    fact = MobilityTax,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, lines 54a through 54e",
)]
fn mobility_tax(people: List<Person, person::OwesMobilityTax>) -> Eval<bool> {
    people.any(person::OwesMobilityTax, |yes| yes)
}

pub const RULES: &[Rule] = &[
    OWES_MOBILITY_TAX,
    MOBILITY_TAX,
    NOT_RESIDENT_ALL_YEAR,
    PART_YEAR_CITY_RESIDENT,
    POSSIBLE_CITY_RESIDENT,
    MIXED_CITY_RESIDENCE,
    YONKERS,
    OTHER_STATE,
    ADDED_BACK,
    BOND_FUND_DIVIDENDS,
    BOND_DIVIDENDS_OVER_TOTAL,
    WITHHELD_ON_1099S,
];
