use super::*;
use crate::engine::Fact;
use crate::facts::retirement_forms;
use crate::scenario::Scenario;
use crate::us::tests::{with_retirement, worker};
use crate::us::{Agi, NetInvestmentIncome, Refund, TotalTax, WithheldOn1099s};

const FORM: &str = "retirement_forms/r1";

/// `worker` with a pension of $10,000.50.
fn retired() -> Scenario {
    with_retirement(worker(2025), "r1", Money::cents(1_000_050))
}

fn ira(scenario: Scenario) -> Scenario {
    scenario
        .set_on::<Ira>(FORM, true)
        .set::<HasTaxedIraMoney>(false)
}

fn dollars<F: Fact<Value = Money>>(scenario: &Scenario) -> Money {
    scenario.eval::<F>().unwrap()
}

fn stops(scenario: &Scenario, name: &str) {
    let gap = format!("unsupported us.unhandled.{name} of return/r1");
    assert_eq!(scenario.blocked::<Refund>(), [gap]);
}

#[test]
fn pensions_and_iras_are_income() {
    let pension = retired().set_on::<retirement_forms::FederalWithheld>(FORM, Money::dollars(900));
    assert_eq!(dollars::<Pensions>(&pension), Money::dollars(10_001));
    assert_eq!(dollars::<IraDistributions>(&pension), Money::ZERO);
    assert_eq!(dollars::<Agi>(&pension), Money::dollars(70_121));
    assert_eq!(dollars::<WithheldOn1099s>(&pension), Money::dollars(900));
    // Only the interest is investment income.
    assert_eq!(
        dollars::<NetInvestmentIncome>(&pension),
        Money::dollars(120)
    );

    let ira = ira(retired());
    assert_eq!(dollars::<Pensions>(&ira), Money::ZERO);
    assert_eq!(dollars::<IraDistributions>(&ira), Money::dollars(10_001));
    // Box 2a is often blank or the same as box 1, with box 2b checked.
    let unclear = ira.set_on::<TaxableNotDetermined>(FORM, true);
    assert_eq!(
        dollars::<IraDistributions>(&unclear),
        Money::dollars(10_001)
    );
    let blank = unclear.set_on::<Taxable>(FORM, Money::ZERO);
    assert_eq!(dollars::<IraDistributions>(&blank), Money::dollars(10_001));
}

// The part of a pension that someone paid for isn't taxed.
#[test]
fn a_partly_taxable_pension() {
    let scenario = retired().set_on::<Taxable>(FORM, Money::dollars(8_000));
    assert_eq!(dollars::<Pensions>(&scenario), Money::dollars(8_000));
}

#[test]
fn rollovers_and_roth_payments_are_not_taxed() {
    for code in [RetirementCode::DirectRolloverG, RetirementCode::RothQ] {
        let scenario = retired()
            .set_on::<Code>(FORM, code)
            .set_on::<Taxable>(FORM, Money::ZERO)
            .set_on::<TaxableNotDetermined>(FORM, true);
        assert_eq!(
            dollars::<Agi>(&scenario),
            Money::dollars(60_120),
            "{code:?}"
        );
        let taxed = scenario.set_on::<Taxable>(FORM, Money::cents(1));
        stops(&taxed, "special_retirement");
    }
}

#[test]
fn the_tax_on_early_withdrawals() {
    let early = |scenario: Scenario| scenario.set_on::<Code>(FORM, RetirementCode::Early1);
    // The question only comes up with code 1.
    assert!(retired().blocked::<Refund>().is_empty());
    assert_eq!(
        early(retired()).blocked::<Refund>(),
        ["facts.may_avoid_early_withdrawal_tax of return/r1"]
    );
    let owes = |scenario: Scenario| early(scenario).set::<facts::MayAvoidEarlyWithdrawalTax>(false);
    for scenario in [retired(), ira(retired())] {
        let normal = dollars::<TotalTax>(&scenario);
        let scenario = owes(scenario);
        // 10% of 10,001 is 1,000.10.
        assert_eq!(
            dollars::<EarlyWithdrawalTax>(&scenario),
            Money::dollars(1_000)
        );
        assert_eq!(
            dollars::<TotalTax>(&scenario),
            normal + Money::dollars(1_000)
        );
    }
    // Only the taxable part counts.
    let part = owes(retired()).set_on::<Taxable>(FORM, Money::dollars(5_000));
    assert_eq!(dollars::<EarlyWithdrawalTax>(&part), Money::dollars(500));
    let excused = early(retired()).set::<facts::MayAvoidEarlyWithdrawalTax>(true);
    stops(&excused, "early_withdrawal_exception");
    let code_2 = retired().set_on::<Code>(FORM, RetirementCode::EarlyWithException2);
    assert_eq!(dollars::<EarlyWithdrawalTax>(&code_2), Money::ZERO);
}

#[test]
fn only_people_with_an_ira_payment_are_asked_about_it() {
    let scenario = retired().set_on::<Ira>(FORM, true);
    assert_eq!(
        scenario.blocked::<Refund>(),
        ["facts.person.has_taxed_ira_money of person/p1"]
    );
    stops(&scenario.set::<HasTaxedIraMoney>(true), "taxed_ira_money");

    // It comes up with everything else that isn't answered yet, not after it.
    let new = Scenario::new(2025).set::<retirement_forms::Complete>(true);
    let new = with_retirement(new, "r1", Money::dollars(1)).set_on::<Ira>(FORM, true);
    let asked = new.blocked::<Agi>();
    let has = |fact: &str| asked.iter().any(|one| one.starts_with(fact));
    assert!(has("facts.person.has_taxed_ira_money") && has("facts.has_other_income"));
}

#[test]
fn what_stops_the_return() {
    let special = |scenario: Scenario| stops(&scenario, "special_retirement");
    special(retired().set_on::<Code>(FORM, RetirementCode::SomethingElse));
    special(retired().set_on::<MovedOrGiven>(FORM, true));
    let cent = Money::cents(1);
    special(retired().set_on::<CapitalGain>(FORM, cent));
    special(retired().set_on::<UnrealizedAppreciation>(FORM, cent));
    special(retired().set_on::<Other>(FORM, cent));
    special(retired().set_on::<RothRollover>(FORM, cent));
    // A pension whose taxable amount isn't known, or isn't there.
    special(retired().set_on::<TaxableNotDetermined>(FORM, true));
    special(retired().set_on::<Taxable>(FORM, Money::ZERO));
    // An IRA payment that the form says is only partly taxable.
    special(ira(retired()).set_on::<Taxable>(FORM, Money::dollars(10_000)));
}
