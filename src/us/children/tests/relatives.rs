//! Every person here is invented.

use super::*;
use crate::us::{EarnedIncomeCredit, EarnedIncomeCreditChildren, OtherDependents};

/// Adds a relative who passes every test, and lived with the filer.
fn with_relative(scenario: Scenario, name: &str, kind: Relationship, birth: Date) -> Scenario {
    let about = &format!("dependent/{name}");
    scenario
        .add(about)
        .set_on::<Relationship>(about, kind)
        .set_on::<child::BirthDate>(about, birth)
        .set_on::<child::GrossIncome>(about, Money::ZERO)
        .set_on::<child::OverHalfOfSupport>(about, true)
        .set_on::<child::SpecialRelative>(about, false)
        .set_on::<child::LivedWithYouMostOfYear>(about, true)
}

const ON: &str = "dependent/r1";

fn couple(year: u16, kind: Relationship, birth: Date) -> Scenario {
    with_relative(parents(year, 150_000), "r1", kind, birth)
}

fn nothing_left(scenario: &Scenario) {
    assert_eq!(scenario.blocked::<Refund>(), Vec::<String>::new());
}

#[test]
fn a_relative_gives_the_smaller_credit() {
    use Relationship::{Grandparent, Parent, ParentInLaw};
    for year in YEARS {
        for kind in [Parent, ParentInLaw, Grandparent] {
            let scenario = couple(year, kind, born(1950, 3, 1));
            nothing_left(&scenario);
            assert_eq!(scenario.eval::<OtherDependents>(), Ok(1));
            assert_eq!(scenario.eval::<ChildCredits>(), Ok(Money::dollars(500)));
        }
        let both = with_child(
            couple(year, Parent, born(1950, 3, 1)),
            "d1",
            born(year - 5, 3, 1),
        );
        nothing_left(&both);
        let child = if year == 2025 { 2_200 } else { 2_000 };
        assert_eq!(both.eval::<ChildCredits>(), Ok(Money::dollars(child + 500)));
    }
}

#[test]
fn the_tests_for_a_relative() {
    for (year, limit) in [(2023, 4_700), (2024, 5_050), (2025, 5_200)] {
        let usual = || couple(year, Relationship::Parent, born(1950, 3, 1));
        let earning = |income| usual().set_on::<child::GrossIncome>(ON, Money::dollars(income));
        nothing_left(&earning(limit - 1));
        stops(&earning(limit), "dependents");
        stops(&earning(limit + 1), "dependents");
        stops(
            &usual().set_on::<child::OverHalfOfSupport>(ON, false),
            "dependents",
        );
        stops(
            &usual().set_on::<child::SpecialRelative>(ON, true),
            "dependents",
        );
        // They don't have to live with the filer.
        nothing_left(&usual().set_on::<child::LivedWithYouMostOfYear>(ON, false));
    }
}

#[test]
fn age_decides_between_a_child_and_a_relative() {
    for year in YEARS {
        for kind in [
            Relationship::Son,
            Relationship::Brother,
            Relationship::Sister,
            Relationship::Grandchild,
            Relationship::Niece,
            Relationship::Nephew,
        ] {
            // 19 on the last day of the year, and not a student or disabled.
            let grown = couple(year, kind, born(year - 19, 12, 31))
                .set_on::<child::FullTimeStudent>(ON, false)
                .set_on::<child::Disabled>(ON, false);
            nothing_left(&grown);
            assert_eq!(grown.eval::<OtherDependents>(), Ok(1));
            // 24, so nobody asks about school.
            let older =
                couple(year, kind, born(year - 24, 12, 31)).set_on::<child::Disabled>(ON, false);
            nothing_left(&older);
        }
        // A young, student or disabled brother is a child instead, so what a child needs is asked.
        let brother = |birth| couple(year, Relationship::Brother, birth);
        let as_a_child = |scenario: Scenario| {
            assert_eq!(
                scenario.blocked::<UnusualDependent>(),
                [
                    "facts.dependent.lived_with_you_all_year of dependent/r1",
                    "facts.dependent.relative_with_more_income of dependent/r1",
                    "facts.dependent.special of dependent/r1"
                ]
            );
        };
        as_a_child(brother(born(year - 18, 1, 1)));
        as_a_child(brother(born(year - 23, 1, 1)).set_on::<child::FullTimeStudent>(ON, true));
        as_a_child(brother(born(year - 40, 1, 1)).set_on::<child::Disabled>(ON, true));
    }
}

#[test]
fn only_what_applies_to_a_relative_is_asked() {
    for year in YEARS {
        let parent = parents(year, 150_000)
            .add(ON)
            .set_on::<Relationship>(ON, Relationship::Parent)
            .set_on::<child::BirthDate>(ON, born(1950, 3, 1));
        assert_eq!(
            parent.blocked::<Refund>(),
            [
                "facts.dependent.gross_income of dependent/r1",
                "facts.dependent.over_half_of_support of dependent/r1",
                "facts.dependent.special_relative of dependent/r1"
            ]
        );
        let young = parents(year, 150_000)
            .add(ON)
            .set_on::<Relationship>(ON, Relationship::Son)
            .set_on::<child::BirthDate>(ON, born(year - 5, 3, 1));
        assert_eq!(
            young.blocked::<Refund>(),
            [
                "facts.dependent.lived_with_you_all_year of dependent/r1",
                "facts.dependent.special of dependent/r1"
            ]
        );
    }
}

/// Someone who isn't married, and supports one relative.
fn alone(year: u16, status: FilingStatus, wages: i64, kind: Relationship) -> Scenario {
    let filer = with_w2(filer(year), "w1", Money::dollars(wages), Money::ZERO)
        .set::<FilingStatus>(status)
        .set::<HasDependents>(true)
        .set::<dependents::Complete>(true)
        .set::<facts::HadLateNumber>(false)
        .set::<facts::PaidForCare>(false)
        .set::<facts::MarriedOrRecentlyWidowed>(false)
        .set::<facts::HasUnlistedChild>(false)
        .set::<facts::LostChildCredits>(false);
    with_relative(filer, "r1", kind, born(1950, 3, 1))
}

#[test]
fn a_relative_can_make_someone_a_head_of_household() {
    use Relationship::{Grandparent, Parent};
    for year in YEARS {
        for kind in [Parent, Grandparent] {
            let head = alone(year, FilingStatus::HeadOfHousehold, 90_000, kind);
            assert_eq!(
                head.blocked::<Refund>(),
                ["facts.paid_over_half_of_home of return/r1"]
            );
            nothing_left(&head.clone().set::<facts::PaidOverHalfOfHome>(true));
            stops(
                &head.set::<facts::PaidOverHalfOfHome>(false),
                "other_status",
            );
            let single = alone(year, FilingStatus::Single, 90_000, kind);
            stops(
                &single.clone().set::<facts::PaidOverHalfOfHome>(true),
                "single_with_children",
            );
            nothing_left(&single.set::<facts::PaidOverHalfOfHome>(false));
        }
        // A parent can have a home of their own. Nobody else can.
        let away = |status, kind| {
            alone(year, status, 90_000, kind).set_on::<child::LivedWithYouMostOfYear>(ON, false)
        };
        let parent = |status| away(status, Parent);
        assert_eq!(
            parent(FilingStatus::HeadOfHousehold).blocked::<Refund>(),
            ["facts.dependent.kept_up_their_home of dependent/r1"]
        );
        let kept_up = |status, yes| parent(status).set_on::<child::KeptUpTheirHome>(ON, yes);
        nothing_left(&kept_up(FilingStatus::HeadOfHousehold, true));
        stops(
            &kept_up(FilingStatus::HeadOfHousehold, false),
            "other_status",
        );
        stops(&kept_up(FilingStatus::Single, true), "single_with_children");
        nothing_left(&kept_up(FilingStatus::Single, false));
        stops(
            &away(FilingStatus::HeadOfHousehold, Grandparent),
            "other_status",
        );
        nothing_left(&away(FilingStatus::Single, Grandparent));
    }
}

// Someone else may claim a child who lives with them, which can still change their filing status.
#[test]
fn a_child_left_off_the_list_stops_a_single_person() {
    for year in YEARS {
        let single = alone(
            year,
            FilingStatus::Single,
            90_000,
            Relationship::Grandparent,
        )
        .set::<facts::PaidOverHalfOfHome>(false);
        nothing_left(&single);
        stops(&single.set::<facts::HasUnlistedChild>(true), "dependents");
        // With a low income, such a child could give even a couple the earned income credit.
        let poor = with_relative(
            parents(year, 30_000),
            "r1",
            Relationship::Grandparent,
            born(1950, 3, 1),
        );
        stops(&poor.set::<facts::HasUnlistedChild>(true), "dependents");
        // A couple with a high income gets nothing from such a child.
        let couple = couple(year, Relationship::Grandparent, born(1950, 3, 1));
        nothing_left(&couple);
    }
}

// The credit without a child has an age test, which a listed child would lift.
#[test]
fn relatives_do_not_count_for_the_earned_income_credit() {
    for year in YEARS {
        let filer = |birth| {
            alone(year, FilingStatus::Single, 9_000, Relationship::Parent)
                .set::<facts::PaidOverHalfOfHome>(false)
                .set::<facts::contact::MainHomeInUs>(true)
                .set::<facts::IsAnothersQualifyingChild>(false)
                .set::<facts::LostEarnedIncomeCredit>(false)
                .set::<person::BirthDate>(birth)
        };
        let usual = filer(born(1980, 5, 5));
        nothing_left(&usual);
        assert_eq!(usual.eval::<EarnedIncomeCreditChildren>(), Ok(0));
        assert!(usual.eval::<EarnedIncomeCredit>().unwrap() > Money::ZERO);
        let young = filer(born(year - 22, 5, 5));
        assert_eq!(young.eval::<EarnedIncomeCredit>(), Ok(Money::ZERO));
    }
}

// Schedule EIC names a child without a valid number, but never a relative.
#[test]
fn relatives_are_never_on_schedule_eic() {
    use crate::us::dependent::CanBeOnScheduleEic;
    for year in YEARS {
        let both = with_child(
            alone(
                year,
                FilingStatus::HeadOfHousehold,
                15_000,
                Relationship::Parent,
            ),
            "d1",
            born(year - 6, 3, 1),
        )
        .set_on::<child::SsnValidForWork>("dependent/d1", false)
        .set::<facts::PaidOverHalfOfHome>(true);
        assert_eq!(both.eval::<EarnedIncomeCreditChildren>(), Ok(0));
        let on_it = |about| both.eval_on::<CanBeOnScheduleEic>(about);
        assert_eq!(on_it("dependent/d1"), Ok(true));
        assert_eq!(on_it(ON), Ok(false));
    }
}

#[test]
fn a_relative_makes_the_name_of_a_released_child_unnecessary() {
    for year in YEARS {
        let base = || {
            let home = alone(
                year,
                FilingStatus::HeadOfHousehold,
                90_000,
                Relationship::Parent,
            )
            .set::<facts::PaidOverHalfOfHome>(true);
            signed(with_child(home, "d1", born(year - 9, 1, 1)), "dependent/d1")
        };
        let apart = |kept_up| {
            base()
                .set_on::<child::LivedWithYouMostOfYear>(ON, false)
                .set_on::<child::KeptUpTheirHome>(ON, kept_up)
        };
        for (family, by_dependent) in [(base(), true), (apart(true), true), (apart(false), false)] {
            nothing_left(&family);
            assert_eq!(family.eval::<HeadByDependent>(), Ok(by_dependent));
            assert_eq!(
                family.eval_on::<dependent::NamedForStatus>("dependent/d1"),
                Ok(!by_dependent)
            );
        }
    }
}
