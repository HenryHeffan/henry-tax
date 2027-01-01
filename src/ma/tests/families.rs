//! Tests of what Massachusetts gives for dependents. Every person here is invented.

use super::*;
use crate::facts::{Relationship, dependent as child, dependents};
use crate::ma::found;

fn born(year: u16, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap()
}

fn with_child(scenario: Scenario, name: &str, birth: Date) -> Scenario {
    let about = &format!("dependent/{name}");
    scenario
        .add(about)
        .set_on::<Relationship>(about, Relationship::Son)
        .set_on::<child::BirthDate>(about, birth)
        .set_on::<child::LivedWithYouAllYear>(about, true)
        .set_on::<child::Special>(about, false)
        .set_on::<child::SsnValidForWork>(about, true)
}

/// Someone with this status, wages and number of children who are 5.
fn family(year: u16, status: FilingStatus, wages: i64, children: u16) -> Scenario {
    let one = wages_only(year, wages);
    let adults = match status {
        FilingStatus::MarriedJoint => couple(one),
        FilingStatus::HeadOfHousehold => one
            .set::<FilingStatus>(status)
            .set::<facts::MarriedOrRecentlyWidowed>(false),
        _ => one,
    };
    let listed = adults
        .set::<facts::PaidOverHalfOfHome>(status == FilingStatus::HeadOfHousehold)
        .set::<facts::HasDependents>(children > 0)
        .set::<facts::HasUnlistedChild>(false)
        .set::<facts::HadLateNumber>(false)
        .set::<facts::PaidForCare>(false)
        .set::<facts::LostChildCredits>(false)
        .set::<dependents::Complete>(true);
    (0..children).fold(listed, |scenario, n| {
        with_child(scenario, &format!("d{n}"), born(year - 5, 3, 1))
    })
}

const STATUSES: [FilingStatus; 3] = [
    FilingStatus::Single,
    FilingStatus::MarriedJoint,
    FilingStatus::HeadOfHousehold,
];

#[test]
fn each_dependent_adds_an_exemption() {
    for year in YEARS {
        for (status, personal) in STATUSES.into_iter().zip([4_400, 8_800, 6_800]) {
            for children in [1, 2, 4] {
                let home = family(year, status, 60_000, children);
                assert_eq!(home.eval::<Dependents>(), Ok(u32::from(children)));
                assert_eq!(
                    home.eval::<PersonalExemption>(),
                    Ok(Money::dollars(personal))
                );
                let each = Money::dollars(1_000 * i64::from(children));
                assert_eq!(home.eval::<DependentExemption>(), Ok(each));
                let total = Money::dollars(personal) + each;
                assert_eq!(home.eval::<TotalExemptions>(), Ok(total));
            }
        }
    }
}

#[test]
fn dependents_raise_the_limits_for_low_income() {
    for year in YEARS {
        for (status, no_tax, limited, counts) in [
            (FilingStatus::Single, 8_000, 14_000, 0),
            (FilingStatus::MarriedJoint, 16_400, 28_700, 1),
            (FilingStatus::HeadOfHousehold, 14_400, 25_200, 1),
        ] {
            for children in [1, 3] {
                let with =
                    |agi| family(year, status, 60_000, children).set::<Agi>(Money::dollars(agi));
                let more = i64::from(children) * counts;
                let no_tax = no_tax + 1_000 * more;
                for (agi, expected) in [(no_tax - 1, true), (no_tax, true), (no_tax + 1, false)] {
                    assert_eq!(
                        with(agi).eval::<NoTaxStatus>(),
                        Ok(expected),
                        "{status:?} {agi}"
                    );
                }
                let limited = limited + 1_750 * more;
                for (agi, some) in [(limited - 1, true), (limited, true), (limited + 1, false)] {
                    let credit = with(agi)
                        .set::<TaxBeforeCredits>(Money::dollars(5_000))
                        .eval::<LimitedIncomeCredit>()
                        .unwrap();
                    assert_eq!(credit > Money::ZERO, some, "{status:?} {agi}");
                }
            }
        }
    }
}

#[test]
fn the_family_credit_depends_on_age_or_disability() {
    for (year, each) in [(2023, 310), (2024, 440), (2025, 440)] {
        let aged = |birth| {
            let none = family(year, FilingStatus::HeadOfHousehold, 60_000, 0);
            with_child(none.set::<facts::HasDependents>(true), "d1", birth)
        };
        let twelve = aged(born(year - 12, 1, 1));
        assert_eq!(twelve.eval::<FamilyCredit>(), Ok(Money::dollars(each)));
        let thirteen = || aged(born(year - 13, 12, 31));
        assert_eq!(
            thirteen().blocked::<FamilyCredit>(),
            ["facts.dependent.cannot_care_for_self of dependent/d1"]
        );
        for (cannot, expected) in [(true, each), (false, 0)] {
            let answered = thirteen().set_on::<child::CannotCareForSelf>("dependent/d1", cannot);
            assert_eq!(
                answered.eval::<FamilyCredit>(),
                Ok(Money::dollars(expected))
            );
        }
    }
    let four = family(2025, FilingStatus::MarriedJoint, 90_000, 4);
    assert_eq!(
        four.eval::<TotalRefundableCredits>(),
        Ok(Money::dollars(1_760))
    );
}

#[test]
fn a_family_includes_everyone() {
    for year in YEARS {
        for (status, adults) in STATUSES.into_iter().zip([1, 2, 1]) {
            for children in [0, 2] {
                let home = family(year, status, 60_000, children);
                assert_eq!(home.eval::<FamilySize>(), Ok(adults + u32::from(children)));
                assert_eq!(home.eval::<needs::ScheduleDi>(), Ok(children > 0));
            }
        }
    }
}

#[test]
fn schedule_di_has_room_for_ten() {
    for year in YEARS {
        for (children, too_many) in [(9, false), (10, false), (11, true)] {
            let home = family(year, FilingStatus::MarriedJoint, 90_000, children);
            assert_eq!(home.eval::<found::ManyDependents>(), Ok(too_many));
            let gap = "unsupported ma.unhandled.many_dependents of return/r1".to_owned();
            assert_eq!(home.blocked::<Refund>().contains(&gap), too_many);
        }
    }
}

// The federal rules stop for these, and so must Massachusetts.
#[test]
fn an_unusual_dependent_stops_this_return_too() {
    for year in YEARS {
        let home = family(year, FilingStatus::MarriedJoint, 90_000, 1)
            .set_on::<child::Special>("dependent/d0", true)
            .set_on::<child::OnlySignedRelease>("dependent/d0", false);
        let gap = "unsupported us.unhandled.dependents of return/r1".to_owned();
        assert!(home.blocked::<Refund>().contains(&gap));
    }
}

#[test]
fn heads_of_household_keep_100_dollars_of_bank_interest() {
    for (status, exempt) in STATUSES.into_iter().zip([100, 200, 100]) {
        let home = family(2023, status, 60_000, 1);
        assert_eq!(
            home.eval::<BankInterestExemption>(),
            Ok(Money::dollars(exempt))
        );
    }
}

// Its form says that the status must be the one on the federal return.
#[test]
fn a_single_parent_with_the_wrong_status_stops_here_too() {
    for year in YEARS {
        let wrong = family(year, FilingStatus::Single, 17_000, 2)
            .set::<facts::PaidOverHalfOfHome>(true)
            .set::<facts::MarriedOrRecentlyWidowed>(false);
        let gap = "unsupported us.unhandled.single_with_children of return/r1".to_owned();
        assert!(wrong.blocked::<Refund>().contains(&gap));
    }
}

#[test]
fn a_disabled_child_who_can_care_for_themselves_is_unclear() {
    for (year, each) in [(2023, 310), (2024, 440), (2025, 440)] {
        let aged = |age, cannot| {
            let none = family(year, FilingStatus::HeadOfHousehold, 90_000, 0)
                .set::<facts::HasDependents>(true)
                .set::<facts::person::BirthDate>(born(year - 90, 5, 5));
            with_child(none, "d1", born(year - age, 5, 5))
                .set_on::<child::FullTimeStudent>("dependent/d1", false)
                .set_on::<child::Disabled>("dependent/d1", true)
                .set_on::<child::CannotCareForSelf>("dependent/d1", cannot)
        };
        let gap = "unsupported ma.unhandled.unclear_disability of return/r1".to_owned();
        assert_eq!(aged(30, false).blocked::<FamilyCredit>(), [gap]);
        for (age, cannot) in [(30, true), (66, false)] {
            let credit = aged(age, cannot).eval::<FamilyCredit>();
            assert_eq!(credit, Ok(Money::dollars(each)));
        }
    }
}

/// Someone's child who lived with the other parent, who signed Form 8332.
fn released(year: u16, age: u16, cannot: Option<bool>) -> Scenario {
    let on = "dependent/d1";
    let none = family(year, FilingStatus::Single, 60_000, 0).set::<facts::HasDependents>(true);
    let home = with_child(none, "d1", born(year - age, 12, 31))
        .set_on::<child::LivedWithYouAllYear>(on, false)
        .set_on::<child::LivedWithYouMostOfYear>(on, false)
        .set_on::<child::OtherParentReleased>(on, true)
        .set_on::<child::SpecialReleased>(on, false);
    match cannot {
        Some(cannot) => home.set_on::<child::CannotCareForSelf>(on, cannot),
        None => home,
    }
}

#[test]
fn a_child_under_13_counts_for_the_parent_who_claims_them_with_form_8332() {
    for (year, each) in [(2023, 310), (2024, 440), (2025, 440)] {
        let young = released(year, 12, None);
        assert_eq!(young.eval::<FamilyCredit>(), Ok(Money::dollars(each)));
        let older = released(year, 13, Some(false));
        assert_eq!(older.eval::<FamilyCredit>(), Ok(Money::ZERO));
        assert_eq!(older.eval::<Dependents>(), Ok(1));
    }
}

#[test]
fn the_family_credit_takes_most_of_the_cost_of_ones_own_household() {
    use crate::facts::massachusetts::KeptUpOwnHousehold;
    for (year, each) in [(2023, 310), (2024, 440), (2025, 440)] {
        for (status, whole_home, own_part, credit) in [
            (FilingStatus::HeadOfHousehold, true, false, each),
            (FilingStatus::Single, false, true, each),
            (FilingStatus::Single, false, false, 0),
            (FilingStatus::MarriedJoint, true, true, each),
            (FilingStatus::MarriedJoint, true, false, 0),
        ] {
            let home = family(year, status, 60_000, 1)
                .set::<facts::PaidOverHalfOfHome>(whole_home)
                .set::<KeptUpOwnHousehold>(own_part);
            let found = home.eval::<FamilyCredit>();
            assert_eq!(found, Ok(Money::dollars(credit)), "{status:?}");
        }
        // It doesn't matter for a child who lives with the other parent, or when nobody counts.
        let away = released(year, 12, None).set::<KeptUpOwnHousehold>(false);
        assert_eq!(away.eval::<FamilyCredit>(), Ok(Money::dollars(each)));
    }
}

#[test]
fn only_someone_who_could_get_the_family_credit_is_asked_about_the_household() {
    let question = "facts.massachusetts.kept_up_own_household of return/r1".to_owned();
    for year in YEARS {
        // Nothing that only Massachusetts asks is answered here.
        let unanswered = |age| {
            let pair = married(with_w2(filer(year), "w1", whole(60_000), Money::ZERO))
                .set::<facts::HasDependents>(true)
                .set::<facts::HasUnlistedChild>(false)
                .set::<facts::HadLateNumber>(false)
                .set::<dependents::Complete>(true);
            with_child(pair, "d1", born(year - age, 3, 1))
                .set_on::<child::FullTimeStudent>("dependent/d1", false)
                .set_on::<child::CannotCareForSelf>("dependent/d1", false)
                .blocked::<FamilyCreditPeople>()
        };
        assert!(unanswered(5).contains(&question), "{:?}", unanswered(5));
        assert!(!unanswered(15).contains(&question), "{:?}", unanswered(15));
    }
}

#[test]
fn form_8332_goes_with_the_return_only_for_a_child_who_counts() {
    let by_release = |home: &Scenario, on: &str| home.eval_on::<dependent::CountsByRelease>(on);
    for year in YEARS {
        assert_eq!(
            by_release(&released(year, 12, None), "dependent/d1"),
            Ok(true)
        );
        let older = released(year, 13, Some(false));
        assert_eq!(by_release(&older, "dependent/d1"), Ok(false));
        let usual = family(year, FilingStatus::HeadOfHousehold, 60_000, 1);
        assert_eq!(by_release(&usual, "dependent/d0"), Ok(false));
    }
}

#[test]
fn without_a_household_nobody_is_asked_about_disability() {
    use crate::facts::massachusetts::KeptUpOwnHousehold;
    for year in YEARS {
        // Whether they are disabled isn't answered.
        let home = |keeps| {
            let none = family(year, FilingStatus::MarriedJoint, 60_000, 0);
            with_child(
                none.set::<facts::HasDependents>(true),
                "d1",
                born(year - 72, 3, 1),
            )
            .set_on::<Relationship>("dependent/d1", Relationship::Parent)
            .set_on::<child::LivedWithYouMostOfYear>("dependent/d1", true)
            .set_on::<child::CannotCareForSelf>("dependent/d1", false)
            .set::<KeptUpOwnHousehold>(keeps)
        };
        for keeps in [true, false] {
            assert_eq!(home(keeps).eval::<found::UnclearDisability>(), Ok(false));
        }
    }
}

#[test]
fn a_disabled_child_with_the_other_parent_has_to_need_care() {
    for (year, credit) in [(2023, 0), (2024, 440), (2025, 440)] {
        for (cannot, expected) in [(false, 0), (true, credit)] {
            let child =
                released(year, 17, Some(cannot)).set_on::<child::Disabled>("dependent/d1", true);
            let people = child.eval::<FamilyCredit>();
            assert_eq!(people, Ok(Money::dollars(expected)));
        }
    }
}

#[test]
fn a_parent_of_65_counts_only_if_they_live_there() {
    let on = "dependent/d1";
    for year in YEARS {
        let aged = |birth, at_home| {
            let none =
                family(year, FilingStatus::Single, 60_000, 0).set::<facts::HasDependents>(true);
            with_child(none, "d1", birth)
                .set_on::<Relationship>(on, Relationship::Parent)
                .set_on::<child::LivedWithYouMostOfYear>(on, at_home)
                .set_on::<child::CannotCareForSelf>(on, false)
                .set_on::<child::Disabled>(on, false)
                .eval_on::<dependent::CountsForFamilyCredit>(on)
        };
        let (old, younger) = (born(year - 65, 12, 31), born(year - 64, 1, 2));
        assert_eq!(aged(old, true), Ok(true));
        assert_eq!(aged(old, false), Ok(false));
        assert_eq!(aged(younger, true), Ok(false));
        assert_eq!(aged(younger, false), Ok(false));
    }
}

#[test]
fn from_2024_an_older_child_who_needs_care_counts_even_with_the_other_parent() {
    for (year, credit) in [(2023, 0), (2024, 440), (2025, 440)] {
        let needs_care = released(year, 13, Some(true));
        assert_eq!(
            needs_care.eval::<FamilyCredit>(),
            Ok(Money::dollars(credit))
        );
    }
    // Before 2024 nobody asks.
    assert_eq!(
        released(2023, 13, None).eval::<FamilyCredit>(),
        Ok(Money::ZERO)
    );
    assert_eq!(
        released(2024, 13, None).blocked::<FamilyCredit>(),
        ["facts.dependent.cannot_care_for_self of dependent/d1"]
    );
}

#[test]
fn a_child_whom_the_other_parent_claims_is_only_on_schedule_di() {
    let on = "dependent/d0";
    for year in YEARS {
        let home = family(year, FilingStatus::HeadOfHousehold, 60_000, 1)
            .set_on::<child::Special>(on, true)
            .set_on::<child::OnlySignedRelease>(on, true);
        assert_eq!(home.eval::<Dependents>(), Ok(0));
        let gap = "unsupported ma.unhandled.released_child of return/r1".to_owned();
        if year == 2023 {
            assert_eq!(home.blocked::<FamilyCredit>(), std::slice::from_ref(&gap));
        } else {
            assert_eq!(home.eval::<FamilyCredit>(), Ok(Money::ZERO));
        }
        assert_eq!(home.eval::<needs::ScheduleDi>(), Ok(true));
        assert_eq!(home.eval::<ReleasedAChild>(), Ok(true));
        // Nobody else fills in that oval, or has a schedule without a reason.
        let single = home.set::<FilingStatus>(FilingStatus::Single);
        assert_eq!(single.eval::<ReleasedAChild>(), Ok(false));
        let usual = family(year, FilingStatus::HeadOfHousehold, 60_000, 1);
        assert_eq!(usual.eval::<ReleasedAChild>(), Ok(false));
        // Only 2023 asks about an older one.
        let teen = signed_teen(year);
        let cares = |cannot| teen.clone().set_on::<child::CannotCareForSelf>(on, cannot);
        if year == 2023 {
            assert_eq!(
                teen.blocked::<FamilyCredit>(),
                ["facts.dependent.cannot_care_for_self of dependent/d0"]
            );
            assert_eq!(cares(true).blocked::<FamilyCredit>(), [gap]);
            assert_eq!(cares(false).eval::<FamilyCredit>(), Ok(Money::ZERO));
        } else {
            assert_eq!(teen.eval::<FamilyCredit>(), Ok(Money::ZERO));
        }
    }
}

fn signed_teen(year: u16) -> Scenario {
    let on = "dependent/d0";
    family(year, FilingStatus::HeadOfHousehold, 60_000, 1)
        .set_on::<child::BirthDate>(on, born(year - 14, 3, 1))
        .set_on::<child::Special>(on, true)
        .set_on::<child::OnlySignedRelease>(on, true)
}

#[test]
fn a_single_parent_lists_a_released_child_for_the_earned_income_credit() {
    let on = "dependent/d0";
    for (wages, listed) in [(15_000, true), (90_000, false)] {
        let single = family(2024, FilingStatus::Single, wages, 1)
            .set::<facts::IsAnothersQualifyingChild>(false)
            .set::<facts::LostEarnedIncomeCredit>(false)
            .set_on::<child::Special>(on, true)
            .set_on::<child::OnlySignedRelease>(on, true);
        assert_eq!(single.eval::<needs::ScheduleDi>(), Ok(listed));
    }
}

#[test]
fn a_dependent_who_died_is_unclear_for_the_family_credit() {
    for year in YEARS {
        let home = |children| {
            family(year, FilingStatus::MarriedJoint, 90_000, children)
                .set::<facts::massachusetts::DependentDied>(true)
        };
        let gap = "unsupported ma.unhandled.dependent_died of return/r1".to_owned();
        assert_eq!(home(1).blocked::<FamilyCredit>(), [gap]);
        assert_eq!(home(0).eval::<FamilyCredit>(), Ok(Money::ZERO));
    }
}
