//! Notices situations that the other rules can't handle. `gaps` then stops the return.

use super::found::{
    AddedBack, BondFundDividends, MixedCityResidence, NotResidentAllYear, OtherState,
    PartYearCityResident, PossibleCityResident, WithheldOn1099s, Yonkers,
};
use super::payments::{CITY_WITHHELD, STATE_WITHHELD};
use crate::engine::{
    Eval, In, List, Money, Person, Return, Rule, all_known, any_known, outcomes, rule,
};
use crate::facts::new_york_person::{
    CityHomeFor184Days, CityResidentAllYear, CityResidentPartOfYear, LivedOrWorkedInYonkers,
    StateResidentAllYear,
};
use crate::facts::w2s::{localities, other, states};
use crate::facts::{
    self, Box14Kind, DividendForms, InterestForms, RetirementForms, State, TaxPlace,
    UnemploymentForms, dividend_forms, interest_forms, retirement_forms, unemployment_forms, w2s,
};

#[rule(
    fact = NotResidentAllYear,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, Who must file",
)]
fn not_resident_all_year(people: List<Person, StateResidentAllYear>) -> Eval<bool> {
    people.any(StateResidentAllYear, |yes| !yes)
}

#[rule(
    fact = PartYearCityResident,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 50",
)]
fn part_year_city_resident(people: List<Person, CityResidentPartOfYear>) -> Eval<bool> {
    people.any(CityResidentPartOfYear, |yes| yes)
}

// It takes a permanent place of abode for substantially all of the year, and 184 days in the city.
// We stop for any living quarters, without asking more.
#[rule(
    fact = PossibleCityResident,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, Item E and the definition of Resident",
)]
fn possible_city_resident(
    people: List<Person, (CityResidentAllYear, CityHomeFor184Days)>,
) -> Eval<bool> {
    // Both must be true of the same person.
    people
        .only(CityHomeFor184Days, |yes| yes)
        .any(CityResidentAllYear, |yes| !yes)
}

// The city resident then works out their share on another form.
#[rule(
    fact = MixedCityResidence,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 47a, Joint returns",
)]
fn mixed_city_residence(
    residents: List<Person, CityResidentAllYear>,
    others: List<Person, CityResidentAllYear>,
) -> Eval<bool> {
    all_known([
        residents.any(CityResidentAllYear, |yes| yes),
        others.any(CityResidentAllYear, |yes| !yes),
    ])
}

#[rule(
    fact = Yonkers,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, lines 55 to 57 and 74",
)]
fn yonkers(
    people: List<Person, LivedOrWorkedInYonkers>,
    rows: List<w2s::Localities, localities::Place>,
) -> Eval<bool> {
    any_known([
        people.any(LivedOrWorkedInYonkers, |yes| yes),
        rows.any(localities::Place, |place| place == TaxPlace::Yonkers),
    ])
}

// Tax paid to another state can be a credit here.
#[rule(
    fact = OtherState,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 41",
)]
fn other_state(
    wages: List<w2s::States, states::State>,
    retirement: List<retirement_forms::States, retirement_forms::states::State>,
    unemployment: List<UnemploymentForms, unemployment_forms::State>,
) -> Eval<bool> {
    let elsewhere = |state| state != State::NY;
    any_known([
        wages.any(states::State, elsewhere),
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

pub const RULES: &[Rule] = &[
    NOT_RESIDENT_ALL_YEAR,
    PART_YEAR_CITY_RESIDENT,
    POSSIBLE_CITY_RESIDENT,
    MIXED_CITY_RESIDENCE,
    YONKERS,
    OTHER_STATE,
    ADDED_BACK,
    BOND_FUND_DIVIDENDS,
    WITHHELD_ON_1099S,
];
