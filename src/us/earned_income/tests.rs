use super::*;
use crate::engine::Parameter;
use crate::facts::{self, person};
use crate::scenario::Scenario;
use crate::us::tests::{filer, married, with_interest, with_w2, worker};
use crate::us::{OtherPaymentsAndCredits, TotalPayments};

/// Each row of the printed table: at least, but less than, and the credit with no qualifying
/// children for a single filer and for a couple filing jointly. The last row for each says in a
/// footnote what its credit is.
fn printed(year: u16) -> Vec<[i64; 4]> {
    let text = match year {
        2023 => include_str!("2023.json"),
        2024 => include_str!("2024.json"),
        _ => include_str!("2025.json"),
    };
    serde_json::from_str(text).unwrap()
}

/// The same for one, two and three children: a single filer's three credits and then a couple's.
/// Nothing is in a cell that has a footnote.
fn printed_with_children(year: u16) -> Vec<(i64, i64, [Option<i64>; 6])> {
    let text = match year {
        2023 => include_str!("2023-children.json"),
        2024 => include_str!("2024-children.json"),
        _ => include_str!("2025-children.json"),
    };
    let rows: Vec<[Option<i64>; 8]> = serde_json::from_str(text).unwrap();
    rows.into_iter()
        .map(|[from, to, a, b, c, d, e, f]| (from.unwrap(), to.unwrap(), [a, b, c, d, e, f]))
        .collect()
}

fn table(year: u16, status: FilingStatus, children: u32) -> Table {
    let children = ChildCount::new(children);
    let joint = status == FilingStatus::MarriedJoint;
    let start = EarnedIncomeCreditPhaseOutStart::for_year(year).unwrap();
    let joint_start = EarnedIncomeCreditPhaseOutStartJoint::for_year(year).unwrap();
    let limit = EarnedIncomeCreditLimit::for_year(year).unwrap();
    let joint_limit = EarnedIncomeCreditLimitJoint::for_year(year).unwrap();
    Table {
        rate: EarnedIncomeCreditRate::for_year(year).unwrap()(children),
        full_income: EarnedIncomeCreditFullIncome::for_year(year).unwrap()(children),
        most: EarnedIncomeCreditMost::for_year(year).unwrap()(children),
        phase_out_start: if joint { joint_start } else { start }(children),
        phase_out_rate: EarnedIncomeCreditPhaseOutRate::for_year(year).unwrap()(children),
        limit: if joint { joint_limit } else { limit }(children),
    }
}

#[test]
fn every_row_of_the_printed_table_with_children() {
    for (year, count) in [(2023, 1_268), (2024, 1_337), (2025, 1_374)] {
        let rows = printed_with_children(year);
        assert_eq!(rows.len(), count);
        let mut next = 0;
        for (from, to, credits) in rows {
            assert_eq!(from, next, "{year}");
            next = to;
            let columns = [FilingStatus::HeadOfHousehold, FilingStatus::MarriedJoint]
                .into_iter()
                .flat_map(|status| [1, 2, 3].map(|children| (status, children)));
            for ((status, children), credit) in columns.zip(credits) {
                let Some(credit) = credit else { continue };
                let table = table(year, status, children);
                for income in [from.max(1), to - 1].map(Money::dollars) {
                    let found = table.credit(income);
                    assert_eq!(
                        found,
                        Money::dollars(credit),
                        "{year} {status:?} {children} {income}"
                    );
                }
            }
        }
    }
}

#[test]
fn every_row_of_the_printed_table() {
    for year in 2023..=2025 {
        let rows = printed(year);
        assert_eq!(rows.len(), 525);
        let mut next = 0;
        for [from, to, single, joint] in rows {
            assert_eq!(from, next, "{year}");
            next = to;
            for (status, credit) in [
                (FilingStatus::Single, single),
                (FilingStatus::MarriedJoint, joint),
            ] {
                let table = table(year, status, 0);
                // The first and last whole dollar in the row. No income has no credit.
                for income in [from.max(1), to - 1].map(Money::dollars) {
                    let credit = if income < table.limit { credit } else { 0 };
                    let found = table.credit(income);
                    assert_eq!(found, Money::dollars(credit), "{year} {status:?} {income}");
                }
            }
        }
    }
}

/// A single filer with these wages, before the questions that are only for this credit.
fn only_earning(year: u16, wages: i64) -> Scenario {
    with_w2(filer(year), "w1", Money::dollars(wages), Money::ZERO)
}

fn earning(year: u16, wages: i64) -> Scenario {
    only_earning(year, wages)
        .set::<contact::MainHomeInUs>(true)
        .set::<IsAnothersQualifyingChild>(false)
        .set::<facts::LostEarnedIncomeCredit>(false)
}

fn credit(scenario: &Scenario) -> Money {
    scenario.eval::<EarnedIncomeCredit>().unwrap()
}

// From the printed tables. Interest raises AGI but not the wages, and only the lower credit counts.
#[test]
fn wages_and_agi() {
    for (year, wages, interest, expected) in [
        (2023, 7_000, 0, 537),
        // AGI of 9,799 is under 9,800, so only the wages count. At 9,800 it is looked up too.
        (2023, 7_000, 2_799, 537),
        (2023, 7_000, 2_800, 537),
        (2023, 7_000, 6_000, 353),
        (2025, 7_000, 4_000, 537),
        (2025, 12_000, 0, 542),
        (2025, 19_103, 0, 0),
        (2025, 19_104, 0, 0),
        (2025, 12_000, 7_103, 0),
        (2025, 12_000, 7_104, 0),
        (2025, 0, 5_000, 0),
    ] {
        let scenario = with_interest(
            earning(year, wages),
            "i1",
            Money::dollars(interest),
            Money::ZERO,
        );
        assert_eq!(
            credit(&scenario),
            Money::dollars(expected),
            "{year} {wages} {interest}"
        );
    }
}

// More than the limit on investment income ends the credit, even when AGI is low enough.
#[test]
fn investment_income() {
    for (year, limit) in [(2023, 11_000), (2024, 11_600), (2025, 11_950)] {
        for (interest, some) in [(limit - 1, true), (limit, true), (limit + 1, false)] {
            let scenario = married(with_interest(
                earning(year, 6_000),
                "i1",
                Money::dollars(interest),
                Money::ZERO,
            ));
            assert_eq!(credit(&scenario) > Money::ZERO, some, "{year} {interest}");
        }
    }
}

#[test]
fn what_rules_it_out() {
    let single = earning(2025, 9_000);
    let couple = married(earning(2025, 9_000));
    let most = Money::dollars(649);
    let bars = |scenario: &Scenario| {
        assert_eq!(credit(scenario), Money::ZERO);
        assert_eq!(scenario.eval::<ForgoesEarnedIncomeCredit>(), Ok(true));
    };
    for scenario in [&single, &couple] {
        assert_eq!(credit(scenario), most);
        assert_eq!(scenario.eval::<ForgoesEarnedIncomeCredit>(), Ok(false));
        assert_eq!(scenario.eval::<OtherPaymentsAndCredits>(), Ok(most));
        assert_eq!(scenario.eval::<TotalPayments>(), Ok(most));
        bars(&scenario.clone().set::<contact::MainHomeInUs>(false));
        let refused = scenario.clone().set::<facts::LostEarnedIncomeCredit>(true);
        assert_eq!(
            refused.blocked::<EarnedIncomeCredit>(),
            ["unsupported us.unhandled.earned_income_credit of return/r1"]
        );
    }
    bars(
        &single
            .clone()
            .set_on::<person::SsnValidForWork>("person/p1", false),
    );
    // Both of a couple need a valid number, but neither can be another person's child.
    bars(
        &couple
            .clone()
            .set_on::<person::SsnValidForWork>("person/p2", false),
    );
    bars(&single.set::<IsAnothersQualifyingChild>(true));
    assert_eq!(credit(&couple.set::<IsAnothersQualifyingChild>(true)), most);

    // The table can say zero for wages just under the limit. Then the box is checked too.
    bars(&earning(2025, 19_103));
    // Without wages the worksheet gives zero, and there is nothing else to ask.
    let no_wages = with_interest(filer(2025), "i1", Money::dollars(5_000), Money::ZERO);
    bars(&no_wages);
    let over = earning(2025, 19_104);
    assert_eq!(over.eval::<ForgoesEarnedIncomeCredit>(), Ok(false));
}

// Nobody whose income or age rules it out is asked about anything else.
#[test]
fn only_asks_people_who_could_get_it() {
    for year in 2023..=2025 {
        assert_eq!(credit(&worker(year)), Money::ZERO);
        let blocked = only_earning(year, 9_000).blocked::<EarnedIncomeCredit>();
        assert_eq!(
            blocked,
            [
                "facts.contact.main_home_in_us of return/r1",
                "facts.is_anothers_qualifying_child of return/r1",
            ]
        );
    }
}
