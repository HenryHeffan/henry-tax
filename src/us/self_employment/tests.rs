//! Tests of businesses. Every amount is invented.

use crate::engine::{EntityId, Fact, Money};
use crate::facts::businesses::{self, costs};
use crate::facts::{self, BusinessCostKind, w2s};
use crate::scenario::Scenario;
use crate::us::tests::{filer, with_w2};
use crate::us::{
    BusinessDeduction, QualifiedBusinessIncome, Refund, SelfEmploymentTax, business, person,
};

const YEARS: std::ops::RangeInclusive<u16> = 2023..=2025;
const ONE: &str = "businesses/b1";

/// Someone with a job that paid this much, and no tips.
fn employee(year: u16, pay: i64) -> Scenario {
    with_w2(filer(year), "w1", Money::dollars(pay), Money::ZERO)
        .set_on::<w2s::SocialSecurityTips>("w2s/w1", Money::ZERO)
}

/// Adds a business of `p1` that was paid this much, with no car and no costs.
fn with_business(scenario: Scenario, name: &str, receipts: i64) -> Scenario {
    let about = &format!("businesses/{name}");
    scenario
        .set::<facts::HasSelfEmployment>(true)
        .set::<facts::HasSelfEmployedDeductions>(false)
        .set::<facts::HasBusinessLossCarryover>(false)
        .set::<facts::HasBusinessTips>(false)
        .set::<businesses::Complete>(true)
        .add(about)
        .set_on::<businesses::Owner>(about, EntityId::new("p1").unwrap())
        .set_on::<businesses::Receipts>(about, Money::dollars(receipts))
        .set_on::<businesses::IsUnusual>(about, false)
        .set_on::<businesses::HasCarCosts>(about, false)
        .set_on::<businesses::UsesHomeOffice>(about, false)
        .set_on::<costs::Complete>(about, true)
}

fn with_cost(scenario: Scenario, kind: BusinessCostKind, cents: i64) -> Scenario {
    let about = "businesses.costs/b1/c1";
    scenario
        .add(about)
        .set_on::<costs::Kind>(about, kind)
        .set_on::<costs::Amount>(about, Money::cents(cents))
}

fn stop(name: &str) -> Vec<String> {
    vec![format!("unsupported us.unhandled.{name} of return/r1")]
}

/// The person's fact, in whole dollars.
fn of_owner<F: Fact<Value = Money>>(scenario: &Scenario) -> Money {
    scenario.eval_on::<F>("person/p1").unwrap()
}

#[test]
fn tax_starts_at_400_of_net_earnings() {
    for year in YEARS {
        let profit = |amount| with_business(filer(year), "b1", amount);
        assert_eq!(profit(432).eval::<SelfEmploymentTax>(), Ok(Money::ZERO));
        // $399.88 is under $400, but $400 once it is rounded.
        assert_eq!(
            profit(433).blocked::<Refund>(),
            stop("unclear_self_employment"),
            "{year}"
        );
        // $401 of net earnings: $49.72 and $11.63, each rounded.
        let over = profit(434);
        assert_eq!(over.eval::<SelfEmploymentTax>(), Ok(Money::dollars(62)));
        assert_eq!(
            of_owner::<person::HalfSelfEmploymentTax>(&over),
            Money::dollars(31)
        );
    }
}

#[test]
fn pay_from_a_job_uses_up_the_social_security_limit() {
    for (year, limit) in [(2023, 160_200), (2024, 168_600), (2025, 176_100)] {
        for (over, room) in [(-1, 1), (0, 0), (1, 0)] {
            let both = with_business(employee(year, limit + over), "b1", 10_000);
            assert_eq!(
                of_owner::<person::SocialSecurityRoom>(&both),
                Money::dollars(room),
                "{year}"
            );
        }
    }
}

#[test]
fn a_car_counts_by_the_mile() {
    // 100 miles at 65.5, 67 and 70 cents, and $5 of tolls.
    for (year, cost) in [(2023, 71), (2024, 72), (2025, 75)] {
        let car = with_business(filer(year), "b1", 10_000)
            .set_on::<businesses::HasCarCosts>(ONE, true)
            .set_on::<businesses::BusinessMiles>(ONE, 100)
            .set_on::<businesses::ParkingAndTolls>(ONE, Money::dollars(5));
        assert_eq!(
            car.eval_on::<business::CarCosts>(ONE),
            Ok(Money::dollars(cost))
        );
    }
}

#[test]
fn only_meals_are_halved() {
    for year in YEARS {
        let cost = |kind| with_cost(with_business(filer(year), "b1", 1_000), kind, 10_100);
        let profit = |kind| cost(kind).eval_on::<business::Profit>(ONE);
        // Half is $50.50.
        assert_eq!(profit(BusinessCostKind::Meals), Ok(Money::dollars(949)));
        for kind in [
            BusinessCostKind::Travel,
            BusinessCostKind::Supplies,
            BusinessCostKind::EquipmentRent,
            BusinessCostKind::Rent,
            BusinessCostKind::Repairs,
            BusinessCostKind::Interest,
            BusinessCostKind::SomethingElse,
        ] {
            assert_eq!(profit(kind), Ok(Money::dollars(899)));
        }
    }
}

#[test]
fn a_loss_stops_but_no_profit_does_not() {
    for year in YEARS {
        let spent = |cents| {
            let paid = with_business(employee(year, 60_000), "b1", 1_000);
            with_cost(paid, BusinessCostKind::Supplies, cents)
        };
        assert_eq!(spent(100_000).blocked::<Refund>(), Vec::<String>::new());
        assert_eq!(spent(100_100).blocked::<Refund>(), stop("business_loss"));
    }
}

#[test]
fn the_deduction_stops_above_the_income_limit() {
    // Pay, $1,000 of profit and $14 off for half of the tax on it come to exactly the limit after the
    // standard deduction: $197,300 and $15,750.
    let earning = |pay| with_business(employee(2025, pay), "b1", 1_000);
    // 20% of $986.
    for pay in [212_063, 212_064] {
        assert_eq!(
            earning(pay).eval::<BusinessDeduction>(),
            Ok(Money::dollars(197))
        );
    }
    assert_eq!(
        earning(212_065).blocked::<BusinessDeduction>(),
        stop("business_over_limit")
    );
}

#[test]
fn what_we_cannot_handle_stops() {
    for year in YEARS {
        let fine = with_business(filer(year), "b1", 60_000);
        assert_eq!(fine.blocked::<Refund>(), Vec::<String>::new(), "{year}");
        let unusual = fine.clone().set_on::<businesses::IsUnusual>(ONE, true);
        let deductions = fine.clone().set::<facts::HasSelfEmployedDeductions>(true);
        let old_loss = fine.set::<facts::HasBusinessLossCarryover>(true);
        for stopped in [unusual, deductions, old_loss] {
            let blocked = stopped.blocked::<Refund>();
            assert!(!blocked.is_empty(), "{year}");
            assert!(
                blocked.iter().all(|why| why.starts_with("unsupported ")),
                "{blocked:?}"
            );
        }
    }
}

#[test]
fn a_car_question_is_only_for_someone_with_a_car() {
    for year in YEARS {
        let car = with_business(filer(year), "b1", 60_000)
            .set_on::<businesses::HasCarCosts>(ONE, true)
            .set_on::<businesses::BusinessMiles>(ONE, 100)
            .set_on::<businesses::ParkingAndTolls>(ONE, Money::ZERO);
        let asked = car.blocked::<Refund>();
        assert_eq!(
            asked,
            [format!("facts.businesses.has_unusual_car of {ONE}")]
        );
        let usual = car.clone().set_on::<businesses::HasUnusualCar>(ONE, false);
        assert_eq!(usual.blocked::<Refund>(), Vec::<String>::new());
        let unusual = car.set_on::<businesses::HasUnusualCar>(ONE, true);
        assert_eq!(unusual.blocked::<Refund>(), stop("unusual_business"));
    }
}

#[test]
fn tips_in_a_business_only_matter_from_2025() {
    for year in YEARS {
        let tipped = with_business(filer(year), "b1", 60_000).set::<facts::HasBusinessTips>(true);
        let stops = if year < 2025 {
            vec![]
        } else {
            stop("business_tips")
        };
        assert_eq!(tipped.blocked::<Refund>(), stops, "{year}");
    }
}

#[test]
fn a_missing_answer_is_asked_for() {
    let nothing = filer(2025)
        .set::<facts::HasSelfEmployment>(true)
        .set::<businesses::Complete>(true)
        .set::<facts::HasSelfEmployedDeductions>(false)
        .set::<facts::HasBusinessLossCarryover>(false)
        .add(ONE)
        .set_on::<businesses::Owner>(ONE, EntityId::new("p1").unwrap());
    let asked = nothing.blocked::<Refund>();
    for name in ["receipts", "is_unusual", "has_car_costs"] {
        let wanted = format!("facts.businesses.{name} of {ONE}");
        assert!(asked.contains(&wanted), "{wanted}: {asked:?}");
    }
}

/// A business that was paid this much, with an ordinary office of this size at home.
fn with_office(year: u16, receipts: i64, area: u32) -> Scenario {
    with_business(filer(year), "b1", receipts)
        .set_on::<businesses::UsesHomeOffice>(ONE, true)
        .set_on::<businesses::HasUnusualHomeOffice>(ONE, false)
        .set_on::<businesses::OfficeSquareFeet>(ONE, area)
}

#[test]
fn a_home_office_counts_by_the_square_foot_up_to_300() {
    for year in YEARS {
        for (area, counts) in [(0, 0), (1, 5), (299, 1_495), (300, 1_500), (301, 1_500)] {
            let office = with_office(year, 20_000, area);
            let counted = office.eval_on::<business::HomeOffice>(ONE);
            assert_eq!(counted, Ok(Money::dollars(counts)));
            let profit = office.eval_on::<business::Profit>(ONE);
            assert_eq!(profit, Ok(Money::dollars(20_000 - counts)));
            let line_29 = office.eval_on::<business::TentativeProfit>(ONE);
            assert_eq!(line_29, Ok(Money::dollars(20_000)));
        }
    }
}

#[test]
fn a_home_office_cannot_make_a_loss() {
    for year in YEARS {
        for (profit, counts) in [(1_001, 1_000), (1_000, 1_000), (999, 999), (0, 0)] {
            let office = with_office(year, profit, 200);
            let counted = office.eval_on::<business::HomeOffice>(ONE);
            assert_eq!(counted, Ok(Money::dollars(counts)), "{year}: {profit}");
        }
        // With a loss already, the office adds nothing to it.
        let loss = with_cost(
            with_office(year, 100, 200),
            BusinessCostKind::Supplies,
            15_000,
        );
        let counted = loss.eval_on::<business::HomeOffice>(ONE);
        assert_eq!(counted, Ok(Money::ZERO));
        let profit = loss.eval_on::<business::Profit>(ONE);
        assert_eq!(profit, Ok(Money::dollars(-50)));
        assert_eq!(loss.blocked::<Refund>(), stop("business_loss"));
    }
}

#[test]
fn only_someone_with_a_home_office_is_asked_about_it() {
    // This is too much for the earned income credit, which has questions of its own.
    for year in YEARS {
        let none = with_business(filer(year), "b1", 60_000)
            .set_on::<businesses::HasUnusualHomeOffice>(ONE, true);
        assert_eq!(none.blocked::<Refund>(), Vec::<String>::new());

        let unusual =
            with_office(year, 60_000, 200).set_on::<businesses::HasUnusualHomeOffice>(ONE, true);
        assert_eq!(unusual.blocked::<Refund>(), stop("unusual_business"));

        let silent = with_business(filer(year), "b1", 60_000)
            .set_on::<businesses::UsesHomeOffice>(ONE, true)
            .blocked::<Refund>();
        for question in ["has_unusual_home_office", "office_square_feet"] {
            let asked = format!("facts.businesses.{question} of {ONE}");
            assert!(silent.contains(&asked), "{silent:?}");
        }
        // Only the form asks for the size of the home.
        assert!(!silent.iter().any(|fact| fact.contains("home_square_feet")));
    }
}

/// Two ordinary businesses of `p1`, paid these amounts.
fn with_two(year: u16, first: i64, second: i64) -> Scenario {
    with_business(with_business(filer(year), "b1", first), "b2", second)
}

#[test]
fn two_businesses_are_taxed_together() {
    for year in YEARS {
        // Neither would owe the tax alone: 92.35% of each is under $400. Together they are like one.
        let two = with_two(year, 300, 400);
        let one = with_business(filer(year), "b1", 700);
        let tax = two.eval::<SelfEmploymentTax>();
        assert!(tax.clone().unwrap() > Money::ZERO);
        assert_eq!(tax, one.eval::<SelfEmploymentTax>());
        let alone = with_business(filer(year), "b1", 400);
        assert_eq!(alone.eval::<SelfEmploymentTax>(), Ok(Money::ZERO));
    }
}

#[test]
fn half_of_the_tax_is_split_by_what_each_was_paid() {
    for year in YEARS {
        // The second was paid as much as the first, and costs took half of it.
        let about = "businesses.costs/b2/c1";
        let two = with_two(year, 40_000, 40_000)
            .add(about)
            .set_on::<costs::Kind>(about, BusinessCostKind::Supplies)
            .set_on::<costs::Amount>(about, Money::dollars(20_000));
        let half = of_owner::<person::HalfSelfEmploymentTax>(&two);
        let row = |name| two.eval_on::<business::QualifiedIncome>(name).unwrap();
        let (first, second) = (row("businesses/b1"), row("businesses/b2"));
        assert_eq!(first - second, Money::dollars(20_000));
        // Each share is rounded, so they can be $1 more than the whole.
        let over = half - (Money::dollars(60_000) - first - second);
        assert!(over == Money::ZERO || over == Money::dollars(-1), "{over}");
        assert_eq!(two.eval::<QualifiedBusinessIncome>(), Ok(first + second));
    }
}

#[test]
fn two_home_offices_or_six_businesses_stop() {
    for year in YEARS {
        let office = |scenario: Scenario, about| {
            scenario
                .set_on::<businesses::UsesHomeOffice>(about, true)
                .set_on::<businesses::HasUnusualHomeOffice>(about, false)
                .set_on::<businesses::OfficeSquareFeet>(about, 100)
        };
        let one = office(with_two(year, 40_000, 40_000), "businesses/b1");
        assert_eq!(one.blocked::<Refund>(), Vec::<String>::new());
        let both = office(one, "businesses/b2");
        assert_eq!(both.blocked::<Refund>(), stop("unusual_business"));

        let many = |count: u32| {
            let names = (1..=count).map(|number| format!("b{number}"));
            names.fold(filer(year), |scenario, name| {
                with_business(scenario, &name, 15_000)
            })
        };
        assert_eq!(many(5).blocked::<Refund>(), Vec::<String>::new());
        assert_eq!(many(6).blocked::<Refund>(), stop("unusual_business"));
    }
}

/// Their deduction is what they earned and $400 or $450, and half of the tax comes off first.
#[test]
fn someone_who_can_be_claimed_counts_profit_as_earned() {
    for (year, more) in [(2023, 400), (2024, 450), (2025, 450)] {
        let claimed =
            with_business(filer(year), "b1", 6_000).set::<crate::facts::person::CanBeClaimed>(true);
        let half = of_owner::<person::HalfSelfEmploymentTax>(&claimed);
        assert!(half > Money::ZERO);
        assert_eq!(
            claimed.eval::<crate::us::StandardDeduction>(),
            Ok(Money::dollars(6_000 + more) - half)
        );
    }
}
