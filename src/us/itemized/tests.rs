use super::*;
use crate::engine::Fact;
use crate::scenario::Scenario;
use crate::us::tests::{with_deduction, with_mortgage, worker};
use crate::us::{InvestmentTaxDeduction, MinimumTaxIncome, NetInvestmentIncome, Refund};
use DeductionKind::{
    GiftOfMoney, GiftOfThings, Medical, PropertyTax, SomethingElse, StateTaxPaidDirectly,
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

// Only a Massachusetts resident with medical costs over the floor is asked. The 2024 floor on an AGI of
// 60,000 is 4,500.
#[test]
fn a_smaller_itemized_deduction_can_be_chosen() {
    use crate::facts::HomeState::{MA, NJ};
    let living = |state, medical: i64, gifts: i64| {
        let scenario = deducting(2024, &[(Medical, medical), (GiftOfMoney, gifts)]);
        earning(scenario, 60_000).set::<facts::person::HomeState>(state)
    };
    let question = ["facts.federal_deduction of return/r1"];
    // 10,000 of medical costs and 4,599, 4,600 or 4,601 of gifts, against 14,600.
    for (gifts, asked, less) in [
        (4_599, true, true),
        (4_600, true, false),
        (4_601, false, false),
    ] {
        let scenario = living(MA, 14_500, gifts);
        assert_eq!(scenario.blocked::<Itemizes>() == question, asked, "{gifts}");
        let chosen = scenario.set::<facts::FederalDeduction>(facts::FederalDeduction::Itemized);
        assert_eq!(chosen.eval::<Itemizes>(), Ok(true));
        assert_eq!(chosen.eval::<ChoseSmallerDeduction>(), Ok(less), "{gifts}");
        assert_eq!(
            dollars_of::<Deduction>(&chosen),
            Money::dollars(10_000 + gifts)
        );
    }
    let kept =
        living(MA, 14_500, 4_599).set::<facts::FederalDeduction>(facts::FederalDeduction::Standard);
    assert_eq!(kept.eval::<Itemizes>(), Ok(false));
    assert_eq!(kept.eval::<ChoseSmallerDeduction>(), Ok(false));
    assert_eq!(dollars_of::<Deduction>(&kept), Money::dollars(14_600));
    // A dollar over the floor, and none.
    assert_eq!(living(MA, 4_501, 0).blocked::<Itemizes>(), question);
    assert_eq!(living(MA, 4_500, 0).eval::<Itemizes>(), Ok(false));
    assert_eq!(living(NJ, 14_500, 0).eval::<Itemizes>(), Ok(false));
}

#[test]
fn state_and_local_taxes_have_a_limit() {
    for (property, deducted) in [(5_999, 9_999), (6_000, 10_000), (6_001, 10_000)] {
        for year in [2023, 2024] {
            let scenario = deducting(
                year,
                &[(StateTaxPaidDirectly, 4_000), (PropertyTax, property)],
            );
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

// Both ways that a smaller itemized deduction can be the better one.
#[test]
fn when_itemizing_less_might_help() {
    let investor = |ordinary: i64, qualified: i64, items: &[_]| {
        let about = "dividend_forms/d1";
        let scenario = earning(deducting(2024, items), ordinary);
        crate::us::tests::with_dividends(scenario, "d1")
            .set::<facts::HasBrieflyHeldDividends>(false)
            .set_on::<dividend_forms::Ordinary>(about, Money::dollars(qualified))
            .set_on::<dividend_forms::Qualified>(about, Money::dollars(qualified))
    };
    let helps = |scenario: &Scenario| scenario.eval::<found::ItemizingMightHelp>().unwrap();
    let property = (PropertyTax, 10_000);

    // The reviewer's example: gifts count for the minimum tax, and the standard deduction doesn't.
    let example = investor(200_000, 700_000, &[property, (GiftOfMoney, 4_500)]);
    assert!(example.eval::<AlternativeMinimumTax>().unwrap() > Money::ZERO);
    assert!(helps(&example));
    stops(&example, "itemizing_might_help");
    // State tax alone: 380 is more than 5% of 4,600.
    assert!(helps(&investor(200_000, 700_000, &[property])));
    assert!(!helps(&investor(
        200_000,
        700_000,
        &[property, (GiftOfMoney, 4_601)]
    )));

    // Investment income tax alone. 3.8% of 10,000 is 380, and 15% of 2,533 is 379.95.
    let near = |gifts| investor(200_000, 50_000, &[property, (GiftOfMoney, gifts)]);
    assert_eq!(near(0).eval::<AlternativeMinimumTax>(), Ok(Money::ZERO));
    assert!(!helps(&near(2_066)));
    assert!(helps(&near(2_067)));
    // Both taxes, and only state tax to itemize.
    let about = "dividend_forms/d1";
    let both = earning(deducting(2023, &[(StateTaxPaidDirectly, 14_000)]), 215_120);
    let both = crate::us::tests::with_dividends(both, "d1")
        .set::<facts::HasBrieflyHeldDividends>(false)
        .set_on::<dividend_forms::Ordinary>(about, Money::dollars(680_000))
        .set_on::<dividend_forms::Qualified>(about, Money::dollars(680_000));
    assert!(both.eval::<AlternativeMinimumTax>().unwrap() > Money::ZERO);
    // 380 is more than 5% of 3,850, but less than 15% of it.
    assert!(helps(&both));
    // Neither tax.
    assert!(!helps(&deducting(2024, &[property, (GiftOfMoney, 4_500)])));
}

#[test]
fn state_tax_on_investment_income() {
    let items = [
        (GiftOfMoney, 16_000),
        (StateTaxPaidDirectly, 20_000),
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
    let standard = deducting(2025, &[(StateTaxPaidDirectly, 15_000)]);
    assert_eq!(dollars_of::<InvestmentTaxDeduction>(&standard), Money::ZERO);
}
