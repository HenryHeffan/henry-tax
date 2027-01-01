//! Tests of a business in Massachusetts. Every amount is invented.

use super::*;
use crate::facts::BusinessCostKind;
use crate::facts::businesses::{self, costs};

/// A job, and the answer about tips that only someone with a business is asked for.
fn job(scenario: Scenario) -> Scenario {
    scenario.set_on::<w2s::SocialSecurityTips>("w2s/w1", Money::ZERO)
}

/// Adds an ordinary business of `p1` that was paid this much, with no car and no costs.
fn with_business(scenario: Scenario, receipts: i64) -> Scenario {
    without_answer(scenario, receipts).set::<massachusetts::HasUnusualBusiness>(false)
}

/// The same, before Massachusetts's own question is answered.
fn without_answer(scenario: Scenario, receipts: i64) -> Scenario {
    let about = "businesses/b1";
    scenario
        .set::<facts::HasSelfEmployment>(true)
        .set::<facts::HasSelfEmployedDeductions>(false)
        .set::<facts::HasBusinessLossCarryover>(false)
        .set::<facts::HasBusinessTips>(false)
        .set::<businesses::Complete>(true)
        .add(about)
        .set_on::<businesses::Owner>(about, EntityId::new("p1").unwrap())
        .set_on::<businesses::Receipts>(about, whole(receipts))
        .set_on::<businesses::IsUnusual>(about, false)
        .set_on::<businesses::HasCarCosts>(about, false)
        .set_on::<businesses::UsesHomeOffice>(about, false)
        .set_on::<costs::Complete>(about, true)
}

fn with_cost(scenario: Scenario, name: &str, kind: BusinessCostKind, amount: i64) -> Scenario {
    let about = &format!("businesses.costs/b1/{name}");
    scenario
        .add(about)
        .set_on::<costs::Kind>(about, kind)
        .set_on::<costs::Amount>(about, whole(amount))
}

fn contributions(scenario: &Scenario, who: &str) -> Money {
    let about = format!("person/{who}");
    scenario
        .eval_on::<person::RetirementContributions>(&about)
        .unwrap()
}

#[test]
fn profit_is_income_like_wages() {
    for year in YEARS {
        let work = job(commuter(year));
        let both = with_cost(
            with_business(work.clone(), 10_500),
            "c1",
            BusinessCostKind::Supplies,
            500,
        );
        assert_eq!(dollars::<BusinessIncome>(&both), whole(10_000));
        assert_eq!(
            dollars::<Income>(&both) - dollars::<Income>(&work),
            whole(10_000)
        );
        assert_eq!(dollars::<Agi>(&both) - dollars::<Agi>(&work), whole(10_000));
        assert!(both.blocked::<Refund>().is_empty());
    }
}

#[test]
fn lines_9_and_18_add_two_kinds_of_cost() {
    use BusinessCostKind::{Commissions, ContractLabor, EquipmentRent, Rent};
    let kinds = [Commissions, ContractLabor, EquipmentRent, Rent];
    let mut scenario = with_business(resident(filer(2025)), 20_000);
    for (kind, (name, amount)) in
        kinds
            .into_iter()
            .zip([("c1", 1), ("c2", 20), ("c3", 300), ("c4", 4_000)])
    {
        scenario = with_cost(scenario, name, kind, amount);
    }
    let about = "businesses/b1";
    let labor = scenario.eval_on::<own_business::CommissionsAndLabor>(about);
    assert_eq!(labor, Ok(whole(21)));
    assert_eq!(
        scenario.eval_on::<own_business::AllRent>(about),
        Ok(whole(4_300))
    );
}

#[test]
fn tax_on_a_business_counts_toward_the_limit() {
    for year in YEARS {
        // Tax on a profit of $434 is $62.
        let small = with_business(resident(filer(year)), 434);
        assert_eq!(contributions(&small, "p1"), whole(62));
        for (withheld, counts) in [(1_937, 1_999), (1_938, 2_000), (1_939, 2_000)] {
            let both = with_business(job(wages_only(year, 30_000)), 434)
                .set_on::<w2s::SocialSecurityWithheld>("w2s/w1", whole(withheld))
                .set_on::<w2s::MedicareWithheld>("w2s/w1", Money::ZERO);
            assert_eq!(contributions(&both, "p1"), whole(counts), "{year}");
        }
    }
}

#[test]
fn a_spouse_cannot_use_what_is_over_the_limit() {
    for year in YEARS {
        let both = with_business(couple(resident(filer(year))), 50_000);
        assert_eq!(contributions(&both, "p1"), whole(2_000));
        assert_eq!(contributions(&both, "p2"), Money::ZERO);
    }
}

#[test]
fn only_someone_with_a_business_is_asked_about_it() {
    for year in YEARS {
        let work = job(commuter(year)).set::<massachusetts::HasUnusualBusiness>(true);
        assert_eq!(work.eval::<BusinessIncome>(), Ok(Money::ZERO));
        assert!(work.blocked::<Refund>().is_empty());

        let unusual = with_business(job(commuter(year)), 10_000)
            .set::<massachusetts::HasUnusualBusiness>(true);
        stops(&unusual, "unusual_business");
        assert!(unusual.blocked::<us::Refund>().is_empty());

        let silent = without_answer(job(commuter(year)), 10_000);
        let missing = silent.blocked::<Refund>();
        let question = "facts.massachusetts.has_unusual_business";
        assert!(
            missing.iter().any(|missing| missing.contains(question)),
            "{missing:?}"
        );
    }
}

#[test]
fn profit_counts_for_no_tax_status_and_the_limited_income_credit() {
    for year in YEARS {
        let profit = |amount| with_business(resident(filer(year)), amount);
        assert_eq!(dollars::<Agi>(&profit(8_000)), whole(8_000));
        assert_eq!(profit(8_000).eval::<NoTaxStatus>(), Ok(true));
        assert_eq!(dollars::<LimitedIncomeCredit>(&profit(8_000)), Money::ZERO);
        // Tax is at most 10% of income over $8,000, which is ten cents here. At $14,000 that is $600, more
        // than the tax after exemptions, so there is no credit.
        assert_eq!(profit(8_001).eval::<NoTaxStatus>(), Ok(false));
        assert!(dollars::<LimitedIncomeCredit>(&profit(8_001)) > Money::ZERO);
        assert!(dollars::<IncomeTax>(&profit(14_000)) < whole(600));
        assert_eq!(dollars::<LimitedIncomeCredit>(&profit(14_000)), Money::ZERO);
    }
}

#[test]
fn a_home_office_only_matters_for_rent_that_is_near_the_limit() {
    for year in YEARS {
        // A tenth of the home is an office. Half of the rest of the rent can be $4,000.
        let renter = |rent| {
            let about = "businesses/b1";
            with_business(resident(filer(year)), 60_000)
                .set::<massachusetts::Rent>(whole(rent))
                .set::<massachusetts::SharedRent>(false)
                .set_on::<businesses::UsesHomeOffice>(about, true)
                .set_on::<businesses::HasUnusualHomeOffice>(about, false)
                .set_on::<businesses::OfficeSquareFeet>(about, 100)
                .set_on::<businesses::HomeSquareFeet>(about, 1_000)
        };
        stops(&renter(8_886), "unclear_rent");
        assert!(renter(8_886).eval::<us::Agi>().is_ok());
        for rent in [8_889, 8_890, 20_000] {
            assert_eq!(renter(rent).eval::<RentDeduction>(), Ok(whole(4_000)));
        }
        // With a roommate, the office can be more of what they paid.
        stops(
            &renter(20_000).set::<massachusetts::SharedRent>(true),
            "unclear_rent",
        );
        // Without rent it can't matter.
        assert_eq!(renter(0).eval::<RentDeduction>(), Ok(Money::ZERO));
        let (home, about) = (renter(0), "businesses/b1");
        let count = home.eval_on::<own_business::OfficeRent>(about);
        assert_eq!(count, Ok(Money::ZERO));
        // And without an office, all of a small rent counts.
        let none = renter(1_000).set_on::<businesses::UsesHomeOffice>(about, false);
        assert_eq!(none.eval::<RentDeduction>(), Ok(whole(500)));
    }
}
