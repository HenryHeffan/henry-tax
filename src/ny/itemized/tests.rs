use super::*;
use crate::engine::Fact;
use crate::ny::tests::city_worker;
use crate::scenario::Scenario;
use crate::us::tests::with_deduction;
use DeductionKind::{GiftOfMoney, Medical};

fn dollars_of<F: Fact<Value = Money>>(scenario: &Scenario) -> Money {
    scenario.eval::<F>().unwrap()
}

/// `city_worker`, who has $4,900 withheld, with another AGI and one deduction.
fn deducting(year: u16, agi: i64, kind: DeductionKind, amount: i64) -> Scenario {
    let scenario = city_worker(year).set_on::<w2s::Wages>("w2s/w1", Money::dollars(agi - 120));
    with_deduction(scenario, "d1", kind, Money::dollars(amount))
}

#[test]
fn new_york_chooses_for_itself() {
    for (gifts, deduction) in [(7_999, 8_000), (8_000, 8_000), (8_001, 8_001)] {
        let scenario = deducting(2025, 60_120, GiftOfMoney, gifts);
        // State income tax never counts here.
        assert_eq!(
            dollars_of::<Deduction>(&scenario),
            Money::dollars(deduction)
        );
        assert_eq!(scenario.eval::<us::Itemizes>(), Ok(false));
    }
}

#[test]
fn medical_costs_have_a_higher_floor() {
    for (paid, deducted) in [(6_012, 0), (6_013, 1)] {
        let scenario = deducting(2025, 60_120, Medical, paid);
        assert_eq!(
            dollars_of::<MedicalDeduction>(&scenario),
            Money::dollars(deducted)
        );
    }
}

#[test]
fn union_dues_count_in_full() {
    let row = "w2s.other/w1/o1";
    // 2% of 60,120 is 1,202. What isn't over it is added back.
    for dues in [1_000, 1_202, 2_000] {
        let scenario = deducting(2025, 60_120, DeductionKind::UnionDues, dues - 100)
            .add(row)
            .set_on::<w2s::other::Kind>(row, Box14Kind::UnionDues)
            .set_on::<w2s::other::Amount>(row, Money::dollars(100));
        assert_eq!(dollars_of::<UnionDues>(&scenario), Money::dollars(dues));
        assert_eq!(
            dollars_of::<ItemizedBeforeCuts>(&scenario),
            Money::dollars(dues)
        );
    }
}

#[test]
fn higher_incomes_deduct_less() {
    let itemized = |agi| {
        let scenario = deducting(2025, agi, GiftOfMoney, 20_000);
        dollars_of::<ItemizedDeductions>(&scenario)
    };
    for (agi, deducted) in [
        (100_000, 20_000),
        (125_000, 17_500),
        (150_000, 15_000),
        (340_700, 15_000),
        // Line 40 takes 4,029 off 24,900. Of the income tax in it, 793 was lost, so 16,764 is left.
        (475_000, 12_573),
        // 5,529 off, and 1,088 of the income tax lost: 15,559, cut in half.
        (525_000, 7_779),
        (1_000_001, 10_000),
        (10_000_000, 10_000),
        (10_000_001, 5_000),
    ] {
        assert_eq!(itemized(agi), Money::dollars(deducted), "{agi}");
    }
}

// The limit can take away at most 80%, and never medical costs.
#[test]
fn the_most_that_is_lost() {
    let scenario = deducting(2025, 940_700, GiftOfMoney, 5_100);
    // 3% of 600,000 is 18,000, but 80% of 10,000 is 8,000. Income tax lost 80% of 4,900.
    let left = Money::dollars(10_000 - 8_000 - (4_900 - 3_920));
    assert_eq!(dollars_of::<ItemizedBeforeCuts>(&scenario), left);
    let scenario = with_deduction(scenario, "d2", Medical, Money::dollars(95_070));
    let left = left + Money::dollars(1_000);
    assert_eq!(dollars_of::<ItemizedBeforeCuts>(&scenario), left);
}

#[test]
fn the_question_about_the_lowest_limit() {
    // Everyone is asked about the limit for married people who file separately.
    for (agi, answer) in [(204_399, false), (204_400, false), (204_401, true)] {
        let scenario = deducting(2025, agi, GiftOfMoney, 100);
        assert_eq!(scenario.eval::<MayBeLimited>(), Ok(answer), "{agi}");
        assert_eq!(dollars_of::<ItemizedOverLimit>(&scenario), Money::ZERO);
    }
}

#[test]
fn whether_new_york_itemizes() {
    for (gifts, answer) in [(7_999, false), (8_000, false), (8_001, true)] {
        let scenario = deducting(2025, 60_120, GiftOfMoney, gifts);
        assert_eq!(scenario.eval::<Itemizes>(), Ok(answer), "{gifts}");
    }
}

#[test]
fn line_46_for_the_highest_incomes() {
    // With only gifts, line 45 is less than what is allowed, so line 46 is less than zero.
    let gifts = deducting(2023, 1_000_001, GiftOfMoney, 20_000)
        .set_on::<w2s::states::Withheld>("w2s.states/w1/s1", Money::ZERO);
    assert!(dollars_of::<ItemizedCut>(&gifts) < Money::ZERO);
    assert_eq!(
        dollars_of::<ItemizedDeductions>(&gifts),
        Money::dollars(10_000)
    );
    for (year, agi, deducted, on_line_46) in [
        (2023, 1_000_001, 10_000, true),
        (2024, 10_000_000, 10_000, true),
        (2024, 10_000_001, 5_000, true),
        (2025, 1_000_001, 10_000, false),
        (2025, 10_000_001, 5_000, false),
    ] {
        let scenario = deducting(year, agi, GiftOfMoney, 20_000);
        let before = dollars_of::<ItemizedBeforeCuts>(&scenario);
        let cut = dollars_of::<ItemizedCut>(&scenario);
        let deducted = Money::dollars(deducted);
        assert_eq!(dollars_of::<ItemizedDeductions>(&scenario), deducted);
        let expected = if on_line_46 {
            before - deducted
        } else {
            Money::ZERO
        };
        assert_eq!(cut, expected, "{year} {agi}");
    }
}
