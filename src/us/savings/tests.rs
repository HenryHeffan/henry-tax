//! Every person and amount here is invented.

use super::*;
use crate::engine::EntityId;
use crate::scenario::Scenario;
use crate::us::Refund;
use crate::us::tests::{filer, married, with_code, with_w2};

const YEARS: [u16; 3] = [2023, 2024, 2025];

/// Answers that change nothing.
fn plain(scenario: Scenario) -> Scenario {
    scenario
        .set::<WasFullTimeStudent>(false)
        .set::<facts::SavingsWithdrawals>(Money::ZERO)
}

fn single(year: u16, code: W2Code, cents: i64) -> Scenario {
    let pay = Money::dollars(24_500);
    let scenario = with_w2(filer(year), "w1", pay, Money::ZERO);
    with_code(scenario, "c1", code, Money::cents(cents))
}

#[test]
fn the_rate_falls_at_each_limit() {
    use FilingStatus::{HeadOfHousehold, MarriedJoint, Single};
    for (year, limits) in [
        (
            2023,
            [
                (Single, [21_750, 23_750, 36_500]),
                (HeadOfHousehold, [32_625, 35_625, 54_750]),
                (MarriedJoint, [43_500, 47_500, 73_000]),
            ],
        ),
        (
            2024,
            [
                (Single, [23_000, 25_000, 38_250]),
                (HeadOfHousehold, [34_500, 37_500, 57_375]),
                (MarriedJoint, [46_000, 50_000, 76_500]),
            ],
        ),
        (
            2025,
            [
                (Single, [23_750, 25_500, 39_500]),
                (HeadOfHousehold, [35_625, 38_250, 59_250]),
                (MarriedJoint, [47_500, 51_000, 79_000]),
            ],
        ),
    ] {
        for (status, limits) in limits {
            for (limit, [upto, over]) in limits.into_iter().zip([[5, 2], [2, 1], [1, 0]]) {
                for (agi, tenths) in [(limit - 1, upto), (limit, upto), (limit + 1, over)] {
                    let rate = single(year, W2Code::D, 100)
                        .set::<FilingStatus>(status)
                        .set::<Agi>(Money::dollars(agi))
                        .set::<TaxForSavingsCredit>(Money::dollars(1))
                        .eval::<SavingsCreditRate>();
                    assert_eq!(rate, Ok(Rate::billionths(tenths * 100_000_000)), "{agi}");
                }
            }
        }
    }
}

#[test]
fn some_codes_count() {
    use W2Code::{AA, BB, C, D, DD, E, EE, F, G, S};
    for (code, counted) in [
        (D, 1_001),
        (E, 1_001),
        (F, 1_001),
        (S, 1_001),
        (AA, 1_001),
        (BB, 1_001),
        (EE, 1_001),
        (C, 0),
        (DD, 0),
        // Only what they say was theirs, and no more than the box has.
        (G, 700),
    ] {
        let saver = plain(single(2025, code, 100_050)).set::<Own457bSavings>(Money::dollars(700));
        let counts = |saver: &Scenario| saver.eval::<person::DeferralsForCredit>();
        assert_eq!(counts(&saver), Ok(Money::dollars(counted)), "{code:?}");
        if code == G {
            let more = saver.set::<Own457bSavings>(Money::dollars(5_000));
            assert_eq!(counts(&more), Ok(Money::dollars(1_001)));
        }
    }
}

#[test]
fn someone_too_young_or_a_student_has_none() {
    for year in YEARS {
        for (born, student, counted) in [
            ((year - 18, 12, 31), false, 500),
            ((year - 17, 1, 1), false, 500),
            ((year - 17, 1, 2), false, 0),
            ((1990, 5, 5), true, 0),
        ] {
            let born = Date::new(born.0, born.1, born.2).unwrap();
            let saver = plain(single(year, W2Code::D, 50_000))
                .set::<BirthDate>(born)
                .set::<WasFullTimeStudent>(student);
            assert_eq!(
                saver.eval::<person::SavingsForCredit>(),
                Ok(Money::dollars(counted))
            );
        }
    }
}

#[test]
fn withdrawals_lower_it_and_2_000_is_the_most() {
    for (saved, withdrawn, counted) in [
        (1_999, 0, 1_999),
        (2_000, 0, 2_000),
        (2_001, 0, 2_000),
        (3_000, 999, 2_000),
        (3_000, 1_001, 1_999),
        (3_000, 3_000, 0),
        (3_000, 3_001, 0),
    ] {
        let saver = plain(single(2025, W2Code::D, saved * 100))
            .set::<facts::SavingsWithdrawals>(Money::dollars(withdrawn));
        assert_eq!(
            saver.eval::<SavingsThatCount>(),
            Ok(Money::dollars(counted)),
            "{saved} less {withdrawn}"
        );
    }
}

#[test]
fn only_someone_who_could_have_it_is_asked() {
    let asked = [
        "facts.savings_withdrawals of return/r1",
        "facts.person.was_full_time_student of person/p1",
    ];
    for year in YEARS {
        let saver = single(year, W2Code::D, 50_000);
        let mut first = saver.blocked::<Refund>();
        first.sort();
        assert_eq!(first, [asked[1]]);
        let worked = saver.set::<WasFullTimeStudent>(false);
        assert_eq!(worked.blocked::<Refund>(), [asked[0]]);
        // A student has nothing to lower.
        let student = worked.set::<WasFullTimeStudent>(true);
        assert!(student.blocked::<Refund>().is_empty());

        // Nobody else: without savings, with a high income or without any tax.
        let pay = |dollars| with_w2(filer(year), "w1", Money::dollars(dollars), Money::ZERO);
        assert!(pay(24_500).blocked::<Refund>().is_empty());
        for dollars in [80_000, 9_000] {
            let other = with_code(pay(dollars), "c1", W2Code::D, Money::dollars(500));
            assert_eq!(other.eval::<SavingsCredit>(), Ok(Money::ZERO));
        }
    }
    let government = single(2025, W2Code::G, 50_000).set::<WasFullTimeStudent>(false);
    assert_eq!(
        government.blocked::<Refund>(),
        ["facts.person.own_457b_savings of person/p1"]
    );
}

#[test]
fn a_couple_must_have_filed_jointly_when_they_took_money_out() {
    let couple = with_w2(
        married(filer(2025)),
        "w1",
        Money::dollars(45_000),
        Money::ZERO,
    );
    let couple = with_w2(couple, "w2", Money::dollars(5_000), Money::ZERO)
        .set_on::<w2s::Owner>("w2s/w2", EntityId::new("p2").unwrap());
    let couple = plain(with_code(couple, "c1", W2Code::D, Money::dollars(1_500)));
    assert!(couple.blocked::<Refund>().is_empty());
    // They saved 1,500, so any withdrawal matters. With 2,001, only more than 1 would.
    let couple = couple.set::<facts::SavingsWithdrawals>(Money::dollars(1));
    assert_eq!(
        couple.blocked::<Refund>(),
        ["facts.filed_jointly_when_withdrawn of return/r1"]
    );
    let apart = couple.clone().set::<FiledJointlyWhenWithdrawn>(false);
    assert_eq!(
        apart.blocked::<Refund>(),
        ["unsupported us.unhandled.unusual_savings_withdrawals of return/r1"]
    );
    let jointly = couple.set::<FiledJointlyWhenWithdrawn>(true);
    assert!(jointly.blocked::<Refund>().is_empty());
}

#[test]
fn it_only_matters_who_took_money_out_if_less_than_the_most_is_left() {
    for (saved, withdrawn, asked) in [(300_000, 1_000, false), (300_000, 1_001, true)] {
        let couple = with_w2(
            married(filer(2025)),
            "w1",
            Money::dollars(50_000),
            Money::ZERO,
        );
        let couple = plain(with_code(couple, "c1", W2Code::D, Money::cents(saved)))
            .set::<facts::SavingsWithdrawals>(Money::dollars(withdrawn));
        assert_eq!(couple.blocked::<Refund>().is_empty(), !asked, "{withdrawn}");
    }
}

#[test]
fn someone_who_is_claimed_has_none() {
    for year in YEARS {
        let claimed =
            plain(single(year, W2Code::D, 100_000)).set::<crate::facts::person::CanBeClaimed>(true);
        assert_eq!(
            claimed.blocked::<Refund>(),
            ["facts.is_claimed of return/r1"]
        );
        let is = |yes| {
            claimed
                .clone()
                .set::<facts::IsClaimed>(yes)
                .eval::<SavingsCredit>()
                .unwrap()
        };
        assert_eq!(is(true), Money::ZERO);
        assert!(is(false) > Money::ZERO);
    }
}
