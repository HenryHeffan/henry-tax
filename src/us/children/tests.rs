use super::*;
use crate::engine::Date;
use crate::facts::{dependent as child, dependents};
use crate::scenario::Scenario;
use crate::us::tests::{filer, married, with_w2};
use crate::us::{EarnedIncomeCreditChildren, Refund, TaxAfterCredits};

const YEARS: [u16; 3] = [2023, 2024, 2025];

fn born(year: u16, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap()
}

/// Adds the filer's own child, who lived with them all year.
fn with_child(scenario: Scenario, name: &str, birth: Date) -> Scenario {
    let about = &format!("dependent/{name}");
    scenario
        .add(about)
        .set_on::<Relationship>(about, Relationship::Daughter)
        .set_on::<child::BirthDate>(about, birth)
        .set_on::<child::LivedWithYouAllYear>(about, true)
        .set_on::<child::Special>(about, false)
        .set_on::<child::SsnValidForWork>(about, true)
}

/// A couple with this much in wages, who said that they have dependents and listed them all.
fn parents(year: u16, wages: i64) -> Scenario {
    let couple = married(filer(year))
        .set::<HasDependents>(true)
        .set::<dependents::Complete>(true)
        .set::<facts::HadLateNumber>(false)
        .set::<facts::PaidForCare>(false)
        .set::<facts::LostChildCredits>(false);
    with_w2(couple, "w1", Money::dollars(wages), Money::ZERO)
}

fn family(year: u16, wages: i64, children: u16) -> Scenario {
    (0..children).fold(parents(year, wages), |scenario, n| {
        with_child(scenario, &format!("d{n}"), born(year - 5, 3, 1))
    })
}

/// The child wasn't there all year.
fn part_of_year(scenario: Scenario, on: &str, most: bool) -> Scenario {
    let scenario = scenario
        .set_on::<child::LivedWithYouAllYear>(on, false)
        .set_on::<child::LivedWithYouMostOfYear>(on, most);
    if most {
        return scenario;
    }
    scenario.set_on::<child::OtherParentReleased>(on, false)
}

fn stops(scenario: &Scenario, name: &str) {
    let gap = format!("unsupported us.unhandled.{name} of return/r1");
    assert_eq!(scenario.blocked::<Refund>(), [gap]);
}

#[test]
fn each_child_lowers_the_tax() {
    for (year, each) in [(2023, 2_000), (2024, 2_000), (2025, 2_200)] {
        let two = family(year, 150_000, 2);
        assert_eq!(two.eval::<ChildCredits>(), Ok(Money::dollars(2 * each)));
        assert_eq!(two.eval::<RefundedChildTaxCredit>(), Ok(Money::ZERO));
        let before = two.eval::<TaxBeforeCredits>().unwrap();
        let after = before - Money::dollars(2 * each);
        assert_eq!(two.eval::<TaxAfterCredits>(), Ok(after));
        assert_eq!(two.blocked::<Refund>(), Vec::<String>::new());
    }
}

#[test]
fn birthdays_decide_which_credit() {
    for year in YEARS {
        let credits = |birth| {
            let one = with_child(parents(year, 150_000), "d1", birth)
                .set_on::<child::FullTimeStudent>("dependent/d1", true);
            assert_eq!(one.blocked::<Refund>(), Vec::<String>::new());
            (
                one.eval::<ChildrenForTaxCredit>(),
                one.eval::<OtherDependents>(),
            )
        };
        assert_eq!(credits(born(year, 12, 31)), (Ok(1), Ok(0)));
        assert_eq!(credits(born(year - 16, 1, 1)), (Ok(1), Ok(0)));
        assert_eq!(credits(born(year - 17, 12, 31)), (Ok(0), Ok(1)));
        assert_eq!(credits(born(year - 23, 1, 1)), (Ok(0), Ok(1)));
    }
}

#[test]
fn older_children_must_be_students_or_disabled() {
    for year in YEARS {
        let aged = |birth| with_child(parents(year, 150_000), "d1", birth);
        let answered = |scenario: Scenario, student, disabled| {
            scenario
                .set_on::<child::FullTimeStudent>("dependent/d1", student)
                .set_on::<child::Disabled>("dependent/d1", disabled)
                // Too much for a relative.
                .set_on::<child::GrossIncome>("dependent/d1", Money::dollars(9_000))
                .eval::<UnusualDependent>()
        };
        // Nobody asks about school or disability under 19.
        let eighteen = aged(born(year - 18, 1, 1));
        assert_eq!(eighteen.eval::<UnusualDependent>(), Ok(false));
        let nineteen = || aged(born(year - 19, 12, 31));
        assert_eq!(
            nineteen().blocked::<UnusualDependent>(),
            ["facts.dependent.full_time_student of dependent/d1"]
        );
        assert_eq!(answered(nineteen(), true, false), Ok(false));
        assert_eq!(answered(nineteen(), false, false), Ok(true));
        assert_eq!(answered(nineteen(), false, true), Ok(false));
        let twenty_four = || aged(born(year - 24, 12, 31));
        assert_eq!(answered(twenty_four(), true, false), Ok(true));
        assert_eq!(answered(twenty_four(), true, true), Ok(false));
        // A child born after the year ended isn't on this return.
        let unborn = aged(born(year + 1, 1, 1));
        assert_eq!(unborn.eval::<UnusualDependent>(), Ok(true));
    }
}

/// Those who can be a qualifying child of someone who isn't their parent.
const KIN: [Relationship; 6] = [
    Relationship::FosterChild,
    Relationship::Grandchild,
    Relationship::Niece,
    Relationship::Nephew,
    Relationship::Brother,
    Relationship::Sister,
];

#[test]
fn young_relatives_count_like_children() {
    let on = "dependent/d0";
    for year in YEARS {
        let own = family(year, 150_000, 1);
        // Nobody asks about other relatives of someone's own child.
        assert_eq!(own.blocked::<Refund>(), Vec::<String>::new());
        for kind in KIN {
            let young = family(year, 150_000, 1).set_on::<Relationship>(on, kind);
            assert_eq!(
                young.blocked::<Refund>(),
                ["facts.dependent.relative_with_more_income of dependent/d0"]
            );
            let answered = |more| {
                young
                    .clone()
                    .set_on::<child::RelativeWithMoreIncome>(on, more)
            };
            assert_eq!(answered(false).blocked::<Refund>(), Vec::<String>::new());
            assert_eq!(answered(false).eval::<Refund>(), own.eval::<Refund>());
            assert_eq!(answered(false).eval::<ChildrenForTaxCredit>(), Ok(1));
            stops(&answered(true), "dependents");
            for change in [
                part_of_year(answered(false), on, false),
                answered(false).set_on::<child::Special>(on, true),
            ] {
                stops(&change, "dependents");
            }
        }
    }
}

#[test]
fn a_stepparent_who_files_alone_is_not_the_parent() {
    let on = "dependent/d1";
    for year in YEARS {
        for kind in [Relationship::Stepson, Relationship::Stepdaughter] {
            let couple = family(year, 150_000, 1).set_on::<Relationship>("dependent/d0", kind);
            assert_eq!(couple.blocked::<Refund>(), Vec::<String>::new());
            let alone = single_parent(year, FilingStatus::HeadOfHousehold)
                .set_on::<Relationship>(on, kind)
                .set::<facts::PaidOverHalfOfHome>(true)
                .set::<facts::MarriedOrRecentlyWidowed>(false);
            assert_eq!(
                alone.blocked::<Refund>(),
                ["facts.dependent.relative_with_more_income of dependent/d1"]
            );
            let answered = |more| {
                alone
                    .clone()
                    .set_on::<child::RelativeWithMoreIncome>(on, more)
            };
            assert_eq!(answered(false).blocked::<Refund>(), Vec::<String>::new());
            assert_eq!(answered(true).eval::<UnusualDependent>(), Ok(true));
        }
    }
}

#[test]
fn older_students_and_disabled_relatives_can_be_children() {
    let on = "dependent/d0";
    for year in YEARS {
        for kind in KIN {
            let aged = |birth, student, disabled| {
                family(year, 150_000, 1)
                    .set_on::<Relationship>(on, kind)
                    .set_on::<child::RelativeWithMoreIncome>(on, false)
                    .set_on::<child::BirthDate>(on, birth)
                    .set_on::<child::FullTimeStudent>(on, student)
                    .set_on::<child::Disabled>(on, disabled)
            };
            for child in [
                aged(born(year - 18, 1, 1), false, false),
                aged(born(year - 23, 1, 1), true, false),
                aged(born(year - 24, 12, 31), true, true),
                aged(born(year - 40, 1, 1), false, true),
            ] {
                assert_eq!(child.blocked::<Refund>(), Vec::<String>::new());
                assert_eq!(child.eval::<OtherDependents>(), Ok(1));
            }
            // Too old, so their income and support are asked about instead.
            let grown = aged(born(year - 24, 12, 31), true, false);
            assert_eq!(grown.blocked::<UnusualDependent>().len(), 3);
        }
    }
}

#[test]
fn a_child_who_is_not_their_own_makes_a_head_of_household() {
    let on = "dependent/d1";
    for (year, kind) in YEARS
        .into_iter()
        .flat_map(|year| KIN.map(|kind| (year, kind)))
    {
        let head = single_parent(year, FilingStatus::HeadOfHousehold)
            .set_on::<Relationship>(on, kind)
            .set_on::<child::RelativeWithMoreIncome>(on, false)
            .set::<facts::PaidOverHalfOfHome>(true)
            .set::<facts::MarriedOrRecentlyWidowed>(false);
        assert_eq!(head.blocked::<Refund>(), Vec::<String>::new());
        assert_eq!(head.eval::<KeptUpAHome>(), Ok(true));
        let alone = single_parent(year, FilingStatus::Single)
            .set_on::<Relationship>(on, kind)
            .set_on::<child::RelativeWithMoreIncome>(on, false)
            .set::<facts::PaidOverHalfOfHome>(true);
        stops(&alone, "single_with_children");
    }
}

#[test]
fn a_child_has_to_be_there_for_more_than_half_of_the_year() {
    let on = "dependent/d1";
    for year in YEARS {
        let head = || {
            single_parent(year, FilingStatus::HeadOfHousehold)
                .set::<facts::PaidOverHalfOfHome>(true)
                .set::<facts::MarriedOrRecentlyWidowed>(false)
        };
        let away = head().set_on::<child::LivedWithYouAllYear>(on, false);
        assert_eq!(
            away.blocked::<Refund>(),
            ["facts.dependent.lived_with_you_most_of_year of dependent/d1"]
        );
        let most = part_of_year(head(), on, true);
        assert_eq!(most.blocked::<Refund>(), Vec::<String>::new());
        assert_eq!(most.eval::<Refund>(), head().eval::<Refund>());
        assert_eq!(most.eval::<KeptUpAHome>(), Ok(true));
        let less = part_of_year(head(), on, false);
        assert_eq!(less.eval::<UnusualDependent>(), Ok(true));
        assert_eq!(less.eval::<KeptUpAHome>(), Ok(false));
    }
}

#[test]
fn too_few_months_contradict_more_than_half_of_the_year() {
    let on = "dependent/d1";
    for year in YEARS {
        let low = |birth| {
            let filer = with_w2(filer(year), "w1", Money::dollars(25_000), Money::ZERO)
                .set::<FilingStatus>(FilingStatus::HeadOfHousehold)
                .set::<HasDependents>(true)
                .set::<dependents::Complete>(true)
                .set::<facts::HadLateNumber>(false)
                .set::<facts::PaidForCare>(false)
                .set::<facts::LostChildCredits>(false)
                .set::<facts::HasUnlistedChild>(false)
                .set::<facts::LostEarnedIncomeCredit>(false)
                .set::<facts::IsAnothersQualifyingChild>(false)
                .set::<facts::PaidOverHalfOfHome>(true)
                .set::<facts::MarriedOrRecentlyWidowed>(false);
            part_of_year(with_child(filer, "d1", birth), on, true)
        };
        let usual = || low(born(year - 5, 3, 1));
        assert!(
            usual()
                .blocked::<Refund>()
                .contains(&"facts.dependent.months_lived_with_you of dependent/d1".to_owned())
        );
        let months = |months| usual().set_on::<child::MonthsLivedWithYou>(on, months);
        assert_eq!(
            months(5).blocked::<EarnedIncomeCreditChildren>(),
            ["unsupported us.unhandled.months_at_home of return/r1"]
        );
        for enough in [6, 7, 11] {
            assert_eq!(months(enough).eval::<EarnedIncomeCreditChildren>(), Ok(1));
        }
        // Nobody asks about a baby.
        let baby = low(born(year, 6, 1));
        assert_eq!(baby.eval::<EarnedIncomeCreditChildren>(), Ok(1));
    }
}

#[test]
fn a_couple_can_have_a_child_who_was_away() {
    let on = "dependent/d0";
    for (year, kind) in YEARS
        .into_iter()
        .flat_map(|year| [Relationship::Son, Relationship::Stepdaughter].map(|kind| (year, kind)))
    {
        let all = family(year, 150_000, 1).set_on::<Relationship>(on, kind);
        let most = part_of_year(all.clone(), on, true);
        // Their income is too high for the months to matter.
        assert_eq!(most.blocked::<Refund>(), Vec::<String>::new());
        assert_eq!(most.eval::<Refund>(), all.eval::<Refund>());
    }
}

fn released_by(scenario: Scenario, on: &str) -> Scenario {
    part_of_year(scenario, on, false).set_on::<child::OtherParentReleased>(on, true)
}

/// A child who lived with their other parent, who signed Form 8332.
fn released(scenario: Scenario, on: &str) -> Scenario {
    released_by(scenario, on).set_on::<child::SpecialReleased>(on, false)
}

#[test]
fn a_released_child_of_18_or_older_stops() {
    let on = "dependent/d1";
    for year in YEARS {
        let aged = |birth| {
            released(single_parent(year, FilingStatus::Single), on)
                .set::<facts::HasUnlistedChild>(false)
                .set_on::<child::BirthDate>(on, birth)
                .set_on::<child::FullTimeStudent>(on, true)
        };
        let under = aged(born(year - 17, 1, 1));
        assert_eq!(under.eval_on::<dependent::ClaimedByRelease>(on), Ok(true));
        // Even the day before, and whether they are a student or not.
        for birth in [
            born(year - 18, 12, 31),
            born(year - 18, 1, 1),
            born(year - 20, 6, 1),
        ] {
            assert_eq!(
                aged(birth).eval_on::<dependent::ClaimedByRelease>(on),
                Ok(false)
            );
            stops(&aged(birth), "dependents");
        }
    }
}

#[test]
fn a_child_at_home_counts_beside_one_who_was_released() {
    for (year, credits) in [(2023, 4_000), (2024, 4_000), (2025, 4_400)] {
        let home = single_parent(year, FilingStatus::HeadOfHousehold)
            .set::<facts::HasUnlistedChild>(false)
            .set::<facts::PaidOverHalfOfHome>(true)
            .set::<facts::MarriedOrRecentlyWidowed>(false);
        let both = released(with_child(home, "d2", born(year - 7, 1, 1)), "dependent/d2");
        assert_eq!(both.blocked::<Refund>(), Vec::<String>::new());
        assert_eq!(both.eval::<KeptUpAHome>(), Ok(true));
        assert_eq!(both.eval::<ChildCredits>(), Ok(Money::dollars(credits)));
        let low = both.set_on::<w2s::Wages>("w2s/w1", Money::dollars(20_000));
        assert_eq!(low.eval::<EarnedIncomeCreditChildren>(), Ok(1));
    }
}

#[test]
fn a_parent_can_claim_a_child_whom_the_other_parent_released() {
    let on = "dependent/d1";
    for (year, credit) in [(2023, 2_000), (2024, 2_000), (2025, 2_200)] {
        let single =
            || single_parent(year, FilingStatus::Single).set::<facts::HasUnlistedChild>(false);
        let away = single()
            .set_on::<child::LivedWithYouAllYear>(on, false)
            .set_on::<child::LivedWithYouMostOfYear>(on, false);
        assert_eq!(
            away.blocked::<UnusualDependent>(),
            ["facts.dependent.other_parent_released of dependent/d1"]
        );
        let claimed = released(single(), on);
        assert_eq!(claimed.blocked::<Refund>(), Vec::<String>::new());
        assert_eq!(claimed.eval::<ChildCredits>(), Ok(Money::dollars(credit)));
        assert_eq!(claimed.eval::<KeptUpAHome>(), Ok(false));
        assert_eq!(claimed.eval::<ListedChildren>(), Ok(false));
        stops(
            &claimed
                .clone()
                .set_on::<child::OtherParentReleased>(on, false),
            "dependents",
        );
        stops(
            &claimed.clone().set_on::<child::SpecialReleased>(on, true),
            "dependents",
        );
        let unsure = released_by(single(), on);
        assert_eq!(
            unsure.blocked::<UnusualDependent>(),
            ["facts.dependent.special_released of dependent/d1"]
        );
        // Without a number that is valid for work, or at 17, they only give the smaller credit.
        let number = claimed.clone().set_on::<child::SsnValidForWork>(on, false);
        assert_eq!(number.eval::<ChildCredits>(), Ok(Money::dollars(500)));
        let older = claimed
            .clone()
            .set_on::<child::BirthDate>(on, born(year - 17, 12, 31));
        assert_eq!(older.eval::<ChildCredits>(), Ok(Money::dollars(500)));
        // Only a parent can. A stepparent can on a joint return, where the spouse is the parent.
        for kind in [
            Relationship::Grandchild,
            Relationship::Stepson,
            Relationship::FosterChild,
        ] {
            let other = claimed.clone().set_on::<Relationship>(on, kind);
            assert_eq!(other.eval::<UnusualDependent>(), Ok(true));
        }
        let couple = released(family(year, 150_000, 1), "dependent/d0")
            .set_on::<Relationship>("dependent/d0", Relationship::Stepson);
        assert_eq!(couple.blocked::<Refund>(), Vec::<String>::new());
        assert_eq!(couple.eval::<ChildCredits>(), Ok(Money::dollars(credit)));
    }
}

#[test]
fn a_released_child_gives_no_earned_income_credit_or_head_of_household() {
    let on = "dependent/d1";
    for year in YEARS {
        let head = released(single_parent(year, FilingStatus::HeadOfHousehold), on)
            .set::<facts::HasUnlistedChild>(false)
            .set::<facts::PaidOverHalfOfHome>(true)
            .set::<facts::MarriedOrRecentlyWidowed>(false);
        stops(&head, "other_status");
        let low = released(single_parent(year, FilingStatus::Single), on)
            .set::<facts::HasUnlistedChild>(false)
            .set_on::<w2s::Wages>("w2s/w1", Money::dollars(12_000));
        assert_eq!(low.eval::<EarnedIncomeCreditChildren>(), Ok(0));
    }
}

#[test]
fn what_stops_a_family() {
    for year in YEARS {
        let usual = || family(year, 150_000, 1);
        let on = "dependent/d0";
        for change in [
            usual().set_on::<Relationship>(on, Relationship::Other),
            part_of_year(usual(), on, false),
            usual()
                .set_on::<child::Special>(on, true)
                .set_on::<child::OnlySignedRelease>(on, false),
        ] {
            stops(&change, "dependents");
        }
        stops(
            &usual().set::<facts::LostChildCredits>(true),
            "child_credits",
        );
        stops(&usual().set::<facts::HadLateNumber>(true), "late_number");
        let unanswered = with_child(
            with_w2(
                married(filer(year))
                    .set::<HasDependents>(true)
                    .set::<dependents::Complete>(true),
                "w1",
                Money::dollars(150_000),
                Money::ZERO,
            ),
            "d1",
            born(year - 5, 3, 1),
        );
        for (children, over) in [(4, false), (5, true)] {
            let family = family(year, 150_000, children);
            assert_eq!(family.eval::<OverFourDependents>(), Ok(over));
            assert_eq!(family.blocked::<Refund>(), Vec::<String>::new());
        }
        assert_eq!(
            unanswered.blocked::<Refund>(),
            [
                "facts.had_late_number of return/r1",
                "facts.lost_child_credits of return/r1",
                "facts.paid_for_care of return/r1"
            ]
        );
    }
}

fn single_parent(year: u16, status: FilingStatus) -> Scenario {
    let filer = with_w2(filer(year), "w1", Money::dollars(90_000), Money::ZERO)
        .set::<FilingStatus>(status)
        .set::<HasDependents>(true)
        .set::<dependents::Complete>(true)
        .set::<facts::HadLateNumber>(false)
        .set::<facts::PaidForCare>(false)
        .set::<facts::LostChildCredits>(false);
    with_child(filer, "d1", born(year - 5, 1, 1))
}

#[test]
fn a_single_parent_who_paid_for_the_home_is_a_head_of_household() {
    for (year, credit) in [(2023, 2_000), (2024, 2_000), (2025, 2_200)] {
        let single = single_parent(year, FilingStatus::Single);
        assert_eq!(
            single.blocked::<Refund>(),
            ["facts.paid_over_half_of_home of return/r1"]
        );
        let paid = |yes| single.clone().set::<facts::PaidOverHalfOfHome>(yes);
        stops(&paid(true), "single_with_children");
        assert_eq!(paid(false).blocked::<Refund>(), Vec::<String>::new());
        assert_eq!(
            paid(false).eval::<ChildCredits>(),
            Ok(Money::dollars(credit))
        );
    }
}

#[test]
fn who_can_be_a_head_of_household() {
    for year in YEARS {
        let head = || single_parent(year, FilingStatus::HeadOfHousehold);
        assert_eq!(
            head().blocked::<Refund>(),
            [
                "facts.married_or_recently_widowed of return/r1",
                "facts.paid_over_half_of_home of return/r1"
            ]
        );
        let answered = |paid, other| {
            head()
                .set::<facts::PaidOverHalfOfHome>(paid)
                .set::<facts::MarriedOrRecentlyWidowed>(other)
        };
        assert_eq!(
            answered(true, false).blocked::<Refund>(),
            Vec::<String>::new()
        );
        stops(&answered(false, false), "other_status");
        stops(&answered(true, true), "other_status");
        stops(
            &answered(true, false).set::<HasDependents>(false),
            "other_status",
        );
    }
}

#[test]
fn a_head_of_household_with_a_low_income_could_mean_another_credit() {
    for (year, limit) in [(2023, 56_838), (2024, 59_899), (2025, 61_555)] {
        let found = |agi| {
            single_parent(year, FilingStatus::HeadOfHousehold)
                .set::<Agi>(Money::dollars(agi))
                .eval::<ChildrenWithLowIncome>()
        };
        assert_eq!(found(limit - 1), Ok(true));
        assert_eq!(found(limit), Ok(false));
        assert_eq!(found(limit + 1), Ok(false));
    }
}

#[test]
fn a_low_income_could_mean_another_credit() {
    for (year, limit) in [(2023, 63_398), (2024, 66_819), (2025, 68_675)] {
        let found = |wages| family(year, wages, 1).eval::<ChildrenWithLowIncome>();
        assert_eq!(found(limit - 1), Ok(true));
        assert_eq!(found(limit), Ok(false));
        assert_eq!(found(limit + 1), Ok(false));
    }
}

#[test]
fn a_high_income_lowers_both_credits() {
    for year in YEARS {
        let lost = |agi| {
            family(year, 100_000, 1)
                .set::<Agi>(Money::dollars(agi))
                .eval::<ChildCreditsReduction>()
        };
        assert_eq!(lost(399_999), Ok(Money::ZERO));
        assert_eq!(lost(400_000), Ok(Money::ZERO));
        // The form's own examples: $425 counts as $1,000, and $1,025 as $2,000.
        assert_eq!(lost(400_001), Ok(Money::dollars(50)));
        assert_eq!(lost(400_425), Ok(Money::dollars(50)));
        assert_eq!(lost(401_000), Ok(Money::dollars(50)));
        assert_eq!(lost(401_025), Ok(Money::dollars(100)));
    }
}

#[test]
fn numbers_that_are_not_valid_for_work() {
    for year in YEARS {
        let child_without =
            family(year, 150_000, 1).set_on::<child::SsnValidForWork>("dependent/d0", false);
        assert_eq!(
            child_without.eval::<ChildCredits>(),
            Ok(Money::dollars(500))
        );

        let one_parent =
            family(year, 150_000, 1).set_on::<person::SsnValidForWork>("person/p1", false);
        assert_eq!(one_parent.eval::<ChildrenForTaxCredit>(), Ok(1));
        let neither = one_parent.set_on::<person::SsnValidForWork>("person/p2", false);
        let expected = u32::from(year < 2025);
        assert_eq!(neither.eval::<ChildrenForTaxCredit>(), Ok(expected));
        assert_eq!(neither.eval::<OtherDependents>(), Ok(1 - expected));
    }
}

/// What is refunded to a family that owes `tax` before credits.
fn refunded(year: u16, wages: i64, children: u16, tax: i64) -> Scenario {
    family(year, wages, children)
        .set::<Agi>(Money::dollars(100_000))
        .set::<TaxBeforeCredits>(Money::dollars(tax))
}

#[test]
fn the_part_that_is_refunded() {
    for (year, most) in [(2023, 1_600), (2024, 1_700), (2025, 1_700)] {
        let back = |wages, children, tax| {
            refunded(year, wages, children, tax).eval::<RefundedChildTaxCredit>()
        };
        assert_eq!(back(80_000, 1, 0), Ok(Money::dollars(most)));
        // With only $100 left over, that is all there is.
        let full = if year == 2025 { 2_200 } else { 2_000 };
        assert_eq!(back(80_000, 1, full - 100), Ok(Money::dollars(100)));
        assert_eq!(back(80_000, 1, full), Ok(Money::ZERO));
        // 15% of the wages over $2,500.
        assert_eq!(back(2_500, 1, 0), Ok(Money::ZERO));
        assert_eq!(back(2_510, 1, 0), Ok(Money::dollars(2)));
        assert_eq!(back(5_000, 2, 0), Ok(Money::dollars(375)));
    }
}

#[test]
fn three_children_can_count_payroll_tax() {
    let with_tax = |children| {
        refunded(2025, 10_000, children, 0)
            .set_on::<w2s::SocialSecurityWithheld>("w2s/w1", Money::cents(200_040))
            .set_on::<w2s::MedicareWithheld>("w2s/w1", Money::cents(30_020))
    };
    // 15% of $7,500 is $1,125, and $2,300.60 rounds to $2,301.
    assert_eq!(
        with_tax(2).eval::<RefundedChildTaxCredit>(),
        Ok(Money::dollars(1_125))
    );
    assert_eq!(
        with_tax(3).eval::<RefundedChildTaxCredit>(),
        Ok(Money::dollars(2_301))
    );
    let less = with_tax(3).set::<EarnedIncomeCredit>(Money::dollars(301));
    assert_eq!(
        less.eval::<RefundedChildTaxCredit>(),
        Ok(Money::dollars(2_000))
    );
}

#[test]
fn nobody_without_children_is_asked_about_them() {
    for year in YEARS {
        let couple = with_w2(
            married(filer(year)),
            "w1",
            Money::dollars(90_000),
            Money::ZERO,
        );
        assert_eq!(couple.eval::<ChildCredits>(), Ok(Money::ZERO));
        assert_eq!(couple.blocked::<Refund>(), Vec::<String>::new());
    }
}

#[test]
fn nobody_listed_is_like_having_no_dependents() {
    for year in YEARS {
        let nobody = parents(year, 30_000);
        assert_eq!(
            nobody.blocked::<UnusualDependent>(),
            ["facts.has_unlisted_child of return/r1"]
        );
        let unlisted = |yes| nobody.clone().set::<facts::HasUnlistedChild>(yes);
        stops(&unlisted(true), "dependents");
        let nobody = unlisted(false);
        assert_eq!(nobody.eval::<ChildrenWithLowIncome>(), Ok(false));
        assert_eq!(nobody.eval::<ChildCredits>(), Ok(Money::ZERO));
        let single = filer(year)
            .set::<HasDependents>(true)
            .set::<dependents::Complete>(true);
        assert_eq!(single.eval::<SingleWithChildren>(), Ok(false));
    }
}

#[test]
fn people_without_dependents_get_no_questions_about_them() {
    for year in YEARS {
        let couple = married(filer(year)).set::<HasDependents>(false);
        let couple = with_w2(couple, "w1", Money::dollars(150_000), Money::ZERO);
        assert_eq!(couple.blocked::<Refund>(), Vec::<String>::new());
    }
}

mod relatives;

/// The filer's own child, whom the other parent claims because the filer signed Form 8332.
fn signed(scenario: Scenario, on: &str) -> Scenario {
    scenario
        .set_on::<child::Special>(on, true)
        .set_on::<child::OnlySignedRelease>(on, true)
}

fn head(year: u16) -> Scenario {
    single_parent(year, FilingStatus::HeadOfHousehold)
        .set::<facts::HasUnlistedChild>(false)
        .set::<facts::PaidOverHalfOfHome>(true)
        .set::<facts::MarriedOrRecentlyWidowed>(false)
}

#[test]
fn a_parent_who_signed_is_still_a_head_of_household() {
    let on = "dependent/d1";
    for year in YEARS {
        let unsure = head(year).set_on::<child::Special>(on, true);
        assert_eq!(
            unsure.blocked::<UnusualDependent>(),
            ["facts.dependent.only_signed_release of dependent/d1"]
        );
        stops(
            &unsure.set_on::<child::OnlySignedRelease>(on, false),
            "dependents",
        );
        let signs = signed(head(year), on);
        assert_eq!(signs.blocked::<Refund>(), Vec::<String>::new());
        assert_eq!(signs.eval::<KeptUpAHome>(), Ok(true));
        assert_eq!(signs.eval::<ChildCredits>(), Ok(Money::ZERO));
        assert_eq!(signs.eval::<OtherDependents>(), Ok(0));
        assert_eq!(signs.eval_on::<dependent::NamedForStatus>(on), Ok(true));
        // Another child who is a dependent makes them one, so no name is needed.
        let two = signed(with_child(head(year), "d2", born(year - 7, 1, 1)), on);
        assert_eq!(two.eval::<ChildrenForTaxCredit>(), Ok(1));
        assert_eq!(two.eval::<OtherDependents>(), Ok(0));
        assert_eq!(two.eval_on::<dependent::NamedForStatus>(on), Ok(false));
        // Only a parent can sign, and only for someone under 18.
        let grandchild = signs
            .clone()
            .set_on::<Relationship>(on, Relationship::Grandchild)
            .set_on::<child::RelativeWithMoreIncome>(on, false);
        stops(&grandchild, "dependents");
        for (birth, counts) in [
            (born(year - 17, 1, 1), true),
            (born(year - 18, 12, 31), false),
        ] {
            let aged = signs.clone().set_on::<child::BirthDate>(on, birth);
            assert_eq!(
                aged.eval_on::<dependent::ReleasedToOtherParent>(on),
                Ok(counts)
            );
            if !counts {
                stops(&aged, "dependents");
            }
        }
    }
}

#[test]
fn a_parent_who_signed_gets_the_same_earned_income_credit() {
    let on = "dependent/d1";
    for year in YEARS {
        let low = head(year)
            .set_on::<w2s::Wages>("w2s/w1", Money::dollars(20_000))
            .set::<facts::LostEarnedIncomeCredit>(false);
        let signs = signed(low.clone(), on);
        assert_eq!(signs.eval::<EarnedIncomeCreditChildren>(), Ok(1));
        assert_eq!(
            signs.eval::<EarnedIncomeCredit>(),
            low.eval::<EarnedIncomeCredit>()
        );
        assert_eq!(signs.eval::<RefundedChildTaxCredit>(), Ok(Money::ZERO));
    }
}

#[test]
fn who_can_sign_for_a_stepchild() {
    let on = "dependent/d1";
    for year in YEARS {
        // Alone, a stepparent isn't the parent.
        let alone = signed(head(year), on)
            .set_on::<Relationship>(on, Relationship::Stepson)
            .set_on::<child::RelativeWithMoreIncome>(on, false);
        stops(&alone, "dependents");
        let couple = signed(family(year, 150_000, 1), "dependent/d0")
            .set_on::<Relationship>("dependent/d0", Relationship::Stepson);
        assert_eq!(couple.blocked::<Refund>(), Vec::<String>::new());
        assert_eq!(couple.eval::<ChildCredits>(), Ok(Money::ZERO));
    }
}

#[test]
fn a_child_has_to_be_born_and_at_home_to_be_released() {
    let on = "dependent/d1";
    for year in YEARS {
        let unborn = signed(head(year), on).set_on::<child::BirthDate>(on, born(year + 1, 2, 1));
        stops(&unborn, "dependents");
        let away = released(single_parent(year, FilingStatus::Single), on)
            .set::<facts::HasUnlistedChild>(false)
            .set_on::<child::BirthDate>(on, born(year + 1, 2, 1));
        stops(&away, "dependents");
        let elsewhere = signed(part_of_year(head(year), on, false), on);
        // Nobody at home makes them a head of household either.
        assert_eq!(
            elsewhere.blocked::<Refund>(),
            [
                "unsupported us.unhandled.dependents of return/r1",
                "unsupported us.unhandled.other_status of return/r1"
            ]
        );
    }
}

#[test]
fn a_signed_child_is_not_one_of_more_than_four() {
    for year in YEARS {
        for (children, over) in [(5, false), (6, true)] {
            let family = signed(family(year, 150_000, children), "dependent/d0");
            assert_eq!(family.eval::<OverFourDependents>(), Ok(over));
        }
    }
}
