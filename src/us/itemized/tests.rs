use super::*;
use crate::engine::Fact;
use crate::scenario::Scenario;
use crate::us::tests::{with_deduction, with_mortgage, worker};
use crate::us::{InvestmentTaxDeduction, MinimumTaxIncome, NetInvestmentIncome, Refund};
use DeductionKind::{
    EarlierStateTax, GiftOfMoney, GiftOfThings, Medical, PropertyTax, SomethingElse,
};

fn dollars_of<F: Fact<Value = Money>>(scenario: &Scenario) -> Money {
    scenario.eval::<F>().unwrap()
}

/// `worker`, whose AGI is $60,120, with some deductions.
fn deducting(year: u16, items: &[(DeductionKind, i64)]) -> Scenario {
    let mut scenario = worker(year);
    for (index, (kind, amount)) in items.iter().enumerate() {
        let name = format!("d{}", index + 1);
        scenario = with_deduction(scenario, &name, *kind, Money::dollars(*amount));
    }
    scenario
}

/// The same person with another AGI.
fn earning(scenario: Scenario, agi: i64) -> Scenario {
    scenario.set_on::<w2s::Wages>("w2s/w1", Money::dollars(agi - 120))
}

fn stops(scenario: &Scenario, name: &str) {
    let gap = format!("unsupported us.unhandled.{name} of return/r1");
    assert_eq!(scenario.blocked::<Refund>(), [gap]);
}

#[test]
fn the_larger_deduction_is_used() {
    for (year, standard) in [(2023, 13_850), (2024, 14_600), (2025, 15_750)] {
        for (gifts, itemizes) in [
            (standard - 1, false),
            (standard, false),
            (standard + 1, true),
        ] {
            let scenario = deducting(year, &[(GiftOfMoney, gifts)]);
            assert_eq!(scenario.eval::<Itemizes>(), Ok(itemizes), "{year} {gifts}");
            let deduction = Money::dollars(gifts.max(standard));
            assert_eq!(dollars_of::<Deduction>(&scenario), deduction);
        }
    }
}

#[test]
fn state_and_local_taxes_have_a_limit() {
    for (property, deducted) in [(5_999, 9_999), (6_000, 10_000), (6_001, 10_000)] {
        for year in [2023, 2024] {
            let scenario = deducting(year, &[(EarlierStateTax, 4_000), (PropertyTax, property)]);
            let deducted = Money::dollars(deducted);
            assert_eq!(dollars_of::<StateTaxDeduction>(&scenario), deducted);
        }
    }
    let large = deducting(2025, &[(PropertyTax, 50_000)]);
    for (agi, limit) in [
        (500_000, 40_000),
        // 30% of a dollar rounds to nothing.
        (500_001, 40_000),
        (500_010, 39_997),
        (599_990, 10_003),
        (600_000, 10_000),
        (700_000, 10_000),
    ] {
        let scenario = earning(large.clone(), agi);
        let limit = Money::dollars(limit);
        assert_eq!(dollars_of::<StateTaxDeduction>(&scenario), limit, "{agi}");
    }
}

#[test]
fn medical_costs_over_the_floor() {
    // 7.5% of 60,120 is 4,509.
    for (paid, deducted) in [(4_508, 0), (4_509, 0), (4_510, 1)] {
        let scenario = deducting(2024, &[(Medical, paid)]);
        assert_eq!(
            dollars_of::<MedicalDeduction>(&scenario),
            Money::dollars(deducted)
        );
    }
}

#[test]
fn interest_and_points() {
    let about = "mortgages/m1";
    let scenario = with_mortgage(worker(2025), "m1", Money::cents(1_000_050))
        .set_on::<Points>(about, Money::cents(100_025));
    assert_eq!(
        dollars_of::<MortgageInterest>(&scenario),
        Money::dollars(11_001)
    );
}

#[test]
fn large_or_unusual_mortgages() {
    let about = "mortgages/m1";
    let loan = |owed: i64, year, month, day| {
        with_mortgage(worker(2025), "m1", Money::dollars(9_000))
            .set_on::<Principal>(about, Money::dollars(owed))
            .set_on::<Started>(about, Date::new(year, month, day).unwrap())
    };
    let limited = |scenario: &Scenario| scenario.eval::<found::LimitedMortgage>().unwrap();
    assert!(!limited(&loan(750_000, 2020, 1, 1)));
    assert!(limited(&loan(750_001, 2020, 1, 1)));
    assert!(limited(&loan(750_001, 2017, 12, 16)));
    assert!(!limited(&loan(750_001, 2017, 12, 15)));
    assert!(!limited(&loan(1_000_000, 2017, 12, 15)));
    assert!(limited(&loan(1_000_001, 2017, 12, 15)));

    // The limit is for all of them together, and the newest one decides which it is.
    let two = with_mortgage(loan(450_001, 2015, 1, 1), "m2", Money::dollars(1));
    assert!(limited(&two));
    let two = two.set_on::<Started>("mortgages/m2", Date::new(2016, 1, 1).unwrap());
    assert!(!limited(&two));

    let plain = loan(300_000, 2020, 1, 1);
    let cent = Money::cents(1);
    stops(
        &plain.clone().set_on::<Limited>(about, true),
        "limited_mortgage",
    );
    stops(
        &plain.clone().set_on::<mortgages::Refund>(about, cent),
        "limited_mortgage",
    );
    stops(
        &plain.set_on::<Principal>(about, Money::ZERO),
        "limited_mortgage",
    );
}

#[test]
fn large_gifts_need_more_forms() {
    let large = |items: &[_]| deducting(2024, items).eval::<found::LargeGifts>().unwrap();
    assert!(!large(&[(GiftOfThings, 500)]));
    assert!(large(&[(GiftOfThings, 501)]));
    // 30% of 60,120 is 18,036.
    assert!(!large(&[(GiftOfMoney, 17_736), (GiftOfThings, 300)]));
    assert!(large(&[(GiftOfMoney, 17_737), (GiftOfThings, 300)]));
    stops(&deducting(2024, &[(GiftOfThings, 501)]), "large_gifts");
}

#[test]
fn other_deductions_stop_the_return() {
    stops(&deducting(2025, &[(SomethingElse, 1)]), "other_deductions");
}

#[test]
fn the_minimum_tax_adds_back_only_state_taxes() {
    for year in 2023..=2025 {
        let itemizing = deducting(year, &[(GiftOfMoney, 10_000), (PropertyTax, 9_000)]);
        assert_eq!(
            dollars_of::<MinimumTaxIncome>(&itemizing),
            Money::dollars(50_120)
        );
        // The standard deduction is added back in full.
        let standard = deducting(year, &[(GiftOfMoney, 10_000)]);
        assert_eq!(
            dollars_of::<MinimumTaxIncome>(&standard),
            Money::dollars(60_120)
        );
    }
}

#[test]
fn state_tax_on_investment_income() {
    let items = [
        (GiftOfMoney, 16_000),
        (EarlierStateTax, 20_000),
        (PropertyTax, 10_000),
    ];
    let scenario = deducting(2025, &items);
    // 20,000 of income tax, times 120 / 60,120 to four places.
    assert_eq!(
        dollars_of::<InvestmentTaxDeduction>(&scenario),
        Money::dollars(40)
    );
    assert_eq!(
        dollars_of::<NetInvestmentIncome>(&scenario),
        Money::dollars(80)
    );
    // Limited to 10,000, of which two thirds is income tax: 6,667 times 0.0020.
    let scenario = deducting(2024, &items);
    assert_eq!(
        dollars_of::<InvestmentTaxDeduction>(&scenario),
        Money::dollars(13)
    );
    let standard = deducting(2025, &[(EarlierStateTax, 15_000)]);
    assert_eq!(dollars_of::<InvestmentTaxDeduction>(&standard), Money::ZERO);
}
