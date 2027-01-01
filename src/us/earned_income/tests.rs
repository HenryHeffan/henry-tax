use super::*;
use crate::engine::{Date, Parameter};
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
/// The last cell of each column has its credit in a footnote, which is only for incomes under the limit.
fn printed_with_children(year: u16) -> Vec<[i64; 8]> {
    let text = match year {
        2023 => include_str!("2023-children.json"),
        2024 => include_str!("2024-children.json"),
        _ => include_str!("2025-children.json"),
    };
    serde_json::from_str(text).unwrap()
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
        for [from, to, credits @ ..] in rows {
            assert_eq!(from, next, "{year}");
            next = to;
            let columns = [FilingStatus::HeadOfHousehold, FilingStatus::MarriedJoint]
                .into_iter()
                .flat_map(|status| [1, 2, 3].map(|children| (status, children)));
            for ((status, children), credit) in columns.zip(credits) {
                let table = table(year, status, children);
                for income in [from.max(1), to - 1].map(Money::dollars) {
                    let credit = if income < table.limit { credit } else { 0 };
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

/// A head of household with these wages and children, who hasn't answered what is only for this credit.
fn parent(year: u16, wages: i64, born: &[u16]) -> Scenario {
    let scenario = only_earning(year, wages)
        .set::<FilingStatus>(FilingStatus::HeadOfHousehold)
        .set::<facts::HasDependents>(true)
        .set::<facts::dependents::Complete>(true)
        .set::<facts::PaidOverHalfOfHome>(true)
        .set::<facts::MarriedOrRecentlyWidowed>(false)
        .set::<facts::HadLateNumber>(false)
        .set::<facts::PaidForCare>(false)
        .set::<facts::HasUnlistedChild>(false)
        .set::<facts::LostChildCredits>(false);
    born.iter()
        .enumerate()
        .fold(scenario, |scenario, (n, born)| {
            let about = &format!("dependent/d{n}");
            scenario
                .add(about)
                .set_on::<facts::Relationship>(about, facts::Relationship::Son)
                .set_on::<child::BirthDate>(about, Date::new(*born, 6, 1).unwrap())
                .set_on::<child::LivedWithYouAllYear>(about, true)
                .set_on::<child::Special>(about, false)
        })
}

fn with_numbers(scenario: Scenario, valid: &[bool]) -> Scenario {
    let answered = scenario
        .set::<contact::MainHomeInUs>(true)
        .set::<IsAnothersQualifyingChild>(false)
        .set::<facts::LostEarnedIncomeCredit>(false);
    valid
        .iter()
        .enumerate()
        .fold(answered, |scenario, (n, valid)| {
            scenario.set_on::<child::SsnValidForWork>(&format!("dependent/d{n}"), *valid)
        })
}

// From the row at $20,000 in the printed tables, where every one of these is at its highest.
#[test]
fn only_children_with_a_valid_number_count() {
    for (year, most) in [
        (2023, [0, 3_995, 6_604, 7_430]),
        (2024, [0, 4_213, 6_960, 7_830]),
        (2025, [0, 4_328, 7_152, 8_046]),
    ] {
        let young = [year - 5; 4];
        let credit = |valid: &[bool]| credit(&with_numbers(parent(year, 20_000, &young), valid));
        // Without one, the credit is the one for no children, which is gone at this income.
        assert_eq!(credit(&[false; 4]), Money::dollars(most[0]));
        assert_eq!(
            credit(&[true, false, false, false]),
            Money::dollars(most[1])
        );
        assert_eq!(credit(&[false, true, true, false]), Money::dollars(most[2]));
        assert_eq!(credit(&[true, true, true, false]), Money::dollars(most[3]));
        assert_eq!(credit(&[true; 4]), Money::dollars(most[3]));
    }
}

#[test]
fn a_parent_can_be_any_age() {
    for year in 2023..=2025 {
        for born in [year - 20, year - 24, year - 70] {
            let birth = Date::new(born, 6, 1).unwrap();
            let one =
                parent(year, 8_000, &[year - 1]).set_on::<person::BirthDate>("person/p1", birth);
            for valid in [true, false] {
                let answered = with_numbers(one.clone(), &[valid]);
                assert_eq!(answered.eval::<LowEarnedIncome>(), Ok(true));
                assert!(credit(&answered) > Money::ZERO, "{year} {born} {valid}");
            }
        }
    }
}

#[test]
fn each_number_of_children_has_its_own_limit() {
    for (year, limits) in [
        (2023, [46_560, 52_918, 56_838]),
        (2024, [49_084, 55_768, 59_899]),
        (2025, [50_434, 57_310, 61_555]),
    ] {
        for (children, limit) in (1..).zip(limits) {
            let low = |wages| {
                with_numbers(
                    parent(year, wages, &vec![year - 5; children]),
                    &vec![true; children],
                )
                .eval::<LowEarnedIncome>()
            };
            assert_eq!(low(limit - 1), Ok(true));
            assert_eq!(low(limit), Ok(false));
            assert_eq!(low(limit + 1), Ok(false));
        }
    }
}

#[test]
fn investment_income_at_its_limit_is_allowed() {
    for (year, limit) in [(2023, 11_000), (2024, 11_600), (2025, 11_950)] {
        let allowed = |interest| {
            let one = with_numbers(parent(year, 20_000, &[year - 5]), &[true]);
            with_interest(one, "i1", Money::dollars(interest), Money::ZERO)
                .eval::<EarnedIncomeCreditIncome>()
        };
        assert_eq!(allowed(limit), Ok(true));
        assert_eq!(allowed(limit + 1), Ok(false));
    }
}

// A child of 17 or older only needs a valid number for this credit.
#[test]
fn a_grown_childs_number_is_only_asked_about_when_income_is_low() {
    for year in 2023..=2025 {
        let asked = "facts.dependent.ssn_valid_for_work of dependent/d0".to_owned();
        let blocked = |wages| parent(year, wages, &[year - 18]).blocked::<EarnedIncomeCredit>();
        assert!(blocked(30_000).contains(&asked));
        assert_eq!(blocked(90_000), Vec::<String>::new());
    }
}

// Step 3 skips the test of where the filer lived.
#[test]
fn a_parents_own_home_doesnt_matter() {
    for year in 2023..=2025 {
        for valid in [true, false] {
            let abroad = with_numbers(parent(year, 8_000, &[year - 5]), &[valid])
                .set::<contact::MainHomeInUs>(false);
            assert_eq!(abroad.eval::<BarredFromEarnedIncomeCredit>(), Ok(false));
            assert!(credit(&abroad) > Money::ZERO);
        }
        let alone = earning(year, 8_000).set::<contact::MainHomeInUs>(false);
        assert_eq!(credit(&alone), Money::ZERO);
    }
}

// They can count for this credit without being a dependent.
#[test]
fn a_low_income_asks_about_a_child_who_isnt_listed() {
    for year in 2023..=2025 {
        let left_out = |wages| {
            with_numbers(parent(year, wages, &[year - 5]), &[true])
                .set::<facts::HasUnlistedChild>(true)
                .blocked::<EarnedIncomeCredit>()
        };
        let gap = "unsupported us.unhandled.dependents of return/r1".to_owned();
        assert!(left_out(20_000).contains(&gap));
        assert_eq!(left_out(90_000), Vec::<String>::new());
    }
}

#[test]
fn someone_who_can_be_claimed_has_none_if_that_person_files() {
    for year in [2023, 2024, 2025] {
        let claimed = earning(year, 4_000).set::<facts::person::CanBeClaimed>(true);
        assert!(
            claimed
                .blocked::<EarnedIncomeCredit>()
                .contains(&"facts.claimer_files of return/r1".into())
        );
        assert_eq!(
            credit(&claimed.clone().set::<facts::ClaimerFiles>(true)),
            Money::ZERO
        );
        if year == 2025 {
            // Nothing says to check line 27c for them.
            let files = claimed.clone().set::<facts::ClaimerFiles>(true);
            assert_eq!(files.eval::<ForgoesEarnedIncomeCredit>(), Ok(false));
        }
        let usual = credit(&earning(year, 4_000));
        assert!(usual > Money::ZERO);
        assert_eq!(credit(&claimed.set::<facts::ClaimerFiles>(false)), usual);
    }
}
