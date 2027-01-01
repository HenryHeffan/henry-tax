//! Tests of the Massachusetts rules together. Every person and form here is invented.

use super::*;
use crate::engine::{Date, EntityId, Fact, RoundTo, Rounding};
use crate::facts::other_states as elsewhere;
use crate::facts::w2s::{other, states};
use crate::facts::{
    self, Box14Kind, DeductionKind, FilingStatus, HadOtherStateTax, HealthInsurance,
    MassachusettsSource, RetirementCode, State, dividend_forms, interest_forms, massachusetts,
    massachusetts_person, unemployment_forms, w2s,
};
use crate::scenario::Scenario;
use crate::us;
use crate::us::tests::{
    filer, married, with_benefits, with_deduction, with_dividends, with_interest, with_retirement,
    with_student_loan, with_unemployment, with_w2, worker,
};

const YEARS: std::ops::RangeInclusive<u16> = 2023..=2025;

/// Adds the answers that only Massachusetts needs.
fn resident(scenario: Scenario) -> Scenario {
    scenario
        .set::<massachusetts::Rent>(Money::ZERO)
        .set::<massachusetts::HasOtherDeductions>(false)
        .set::<massachusetts::HasOtherCredits>(false)
        .set::<massachusetts::OwesUseTax>(false)
        .set::<massachusetts::DependentDied>(false)
        .set::<massachusetts::KeptUpOwnHousehold>(true)
        .set::<facts::person::HomeState>(facts::HomeState::MA)
        .set::<massachusetts_person::HealthInsurance>(HealthInsurance::MassHealth)
}

/// Adds a spouse without income.
fn couple(scenario: Scenario) -> Scenario {
    let spouse = "person/p2";
    married(scenario)
        .set_on::<facts::person::HomeState>(spouse, facts::HomeState::MA)
        .set_on::<massachusetts_person::HealthInsurance>(spouse, HealthInsurance::MassHealth)
}

fn with_state(
    scenario: Scenario,
    row: &str,
    state: State,
    wages: i64,
    withheld: Money,
) -> Scenario {
    let about = &format!("w2s.states/{row}");
    scenario
        .add(about)
        .set_on::<states::State>(about, state)
        .set_on::<states::Wages>(about, Money::dollars(wages))
        .set_on::<states::Withheld>(about, withheld)
}

fn with_other(scenario: Scenario, row: &str, kind: Box14Kind, amount: Money) -> Scenario {
    let about = &format!("w2s.other/{row}");
    scenario
        .add(about)
        .set_on::<other::Kind>(about, kind)
        .set_on::<other::Amount>(about, amount)
}

/// Changes the state tax withheld on the only W-2.
fn with_state_tax(scenario: Scenario, withheld: Money) -> Scenario {
    scenario.set_on::<states::Withheld>("w2s.states/w1/s1", withheld)
}

fn from_bank(scenario: Scenario, name: &str, massachusetts: bool) -> Scenario {
    let about = &format!("interest_forms/{name}");
    scenario.set_on::<interest_forms::MassachusettsBank>(about, massachusetts)
}

/// Wages of $60,000 and interest of $120 from a Massachusetts bank, with $2,900 withheld.
fn commuter(year: u16) -> Scenario {
    let scenario = from_bank(resident(worker(year)), "i1", true);
    with_state(scenario, "w1/s1", State::MA, 60_000, Money::dollars(2_900))
}

/// A single person with these wages and nothing else.
fn wages_only(year: u16, wages: i64) -> Scenario {
    let scenario = with_w2(filer(year), "w1", Money::dollars(wages), Money::ZERO);
    with_state(resident(scenario), "w1/s1", State::MA, wages, Money::ZERO)
}

fn dollars<F: Fact<Value = Money>>(scenario: &Scenario) -> Money {
    scenario.eval::<F>().unwrap()
}

fn whole(amount: i64) -> Money {
    Money::dollars(amount)
}

fn gap(name: &str) -> String {
    format!("unsupported ma.unhandled.{name} of return/r1")
}

fn stops(scenario: &Scenario, name: &str) {
    assert!(scenario.blocked::<Refund>().contains(&gap(name)), "{name}");
}

#[test]
fn a_whole_return() {
    for year in YEARS {
        let worker = commuter(year);
        // $100 of the interest wasn't taxed in 2023.
        let interest = if year == 2023 { 20 } else { 120 };
        assert_eq!(dollars::<Income>(&worker), whole(60_000 + interest));
        assert_eq!(dollars::<TotalDeductions>(&worker), Money::ZERO);
        assert_eq!(dollars::<TotalExemptions>(&worker), whole(4_400));
        assert_eq!(dollars::<TaxableIncome>(&worker), whole(55_600 + interest));
        // 5% of 55,620 is 2,781, and of 55,720 is 2,786.
        let tax = if year == 2023 { 2_781 } else { 2_786 };
        assert_eq!(dollars::<TotalTax>(&worker), whole(tax));
        assert_eq!(dollars::<Refund>(&worker), whole(2_900 - tax));
        assert_eq!(dollars::<AmountOwed>(&worker), Money::ZERO);
        assert_eq!(worker.eval::<needs::ScheduleB>(), Ok(false));
    }
}

#[test]
fn what_is_missing_is_asked() {
    let scenario = from_bank(worker(2025), "i1", true);
    let scenario = with_state(scenario, "w1/s1", State::MA, 60_000, Money::ZERO);
    let missing = scenario.blocked::<AmountOwed>();
    for fact in [
        "facts.person.home_state of person/p1",
        "facts.massachusetts_person.health_insurance of person/p1",
        "facts.massachusetts.rent of return/r1",
        "facts.massachusetts.has_other_deductions of return/r1",
        "facts.massachusetts.has_other_credits of return/r1",
        "facts.massachusetts.owes_use_tax of return/r1",
    ] {
        assert!(
            missing.iter().any(|missing| missing == fact),
            "{fact}: {missing:?}"
        );
    }
    // These don't apply to this return.
    for fact in ["dividends", "things", "housing", "payment"] {
        assert!(
            !missing.iter().any(|missing| missing.contains(fact)),
            "{missing:?}"
        );
    }
    let scenario = with_state(
        resident(worker(2025)),
        "w1/s1",
        State::MA,
        60_000,
        Money::ZERO,
    );
    assert_eq!(
        scenario.blocked::<BankInterest>(),
        ["facts.interest_forms.massachusetts_bank of interest_forms/i1"]
    );
}

#[test]
fn bank_interest_had_an_exemption_in_2023() {
    let interest = |year, amount, joint| {
        let scenario = with_interest(filer(year), "i1", whole(amount), Money::ZERO);
        let scenario = from_bank(resident(scenario), "i1", true);
        let scenario = if joint { couple(scenario) } else { scenario };
        dollars::<TaxedBankInterest>(&scenario)
    };
    for (amount, single, joint) in [
        (0, 0, 0),
        (99, 0, 0),
        (100, 0, 0),
        (101, 1, 0),
        (201, 101, 1),
    ] {
        assert_eq!(interest(2023, amount, false), whole(single));
        assert_eq!(interest(2023, amount, true), whole(joint));
        assert_eq!(interest(2024, amount, false), whole(amount));
        assert_eq!(interest(2025, amount, true), whole(amount));
    }
}

#[test]
fn a_public_employee_is_taxed_on_pension_contributions() {
    let base = |state_wages| {
        let scenario = with_w2(filer(2025), "w1", whole(50_000), Money::ZERO);
        let scenario = with_other(
            scenario,
            "w1/o1",
            Box14Kind::PublicPension414h,
            whole(1_500),
        );
        let scenario = with_state(
            resident(scenario),
            "w1/s1",
            State::MA,
            state_wages,
            Money::ZERO,
        );
        scenario.set_on::<w2s::MedicareWithheld>("w2s/w1", whole(400))
    };
    let scenario = base(51_500);
    assert_eq!(dollars::<Wages>(&scenario), whole(51_500));
    assert_eq!(dollars::<TotalDeductions>(&scenario), whole(1_900));
    for unexplained in [50_000, 51_499, 51_501] {
        stops(&base(unexplained), "unclear_wages");
    }
    // Without a contribution, both boxes are the same.
    stops(
        &with_state(commuter(2025), "w1/s2", State::MA, 1, Money::ZERO),
        "unclear_wages",
    );
    // Without a state, the contribution may be to another one.
    let nowhere = resident(with_w2(filer(2025), "w1", whole(50_000), Money::ZERO));
    assert_eq!(dollars::<Wages>(&nowhere), whole(50_000));
    let nowhere = with_other(nowhere, "w1/o1", Box14Kind::PublicPension414h, whole(1));
    stops(&nowhere, "unclear_wages");
}

#[test]
fn each_spouse_has_a_limit_on_contributions() {
    for (first, second, both) in [
        (1_999, 0, 1_999),
        (2_000, 0, 2_000),
        (2_001, 0, 2_000),
        (3_000, 500, 2_500),
        (3_000, 3_000, 4_000),
    ] {
        let scenario = with_w2(married(filer(2025)), "w1", whole(50_000), Money::ZERO);
        let scenario = with_w2(scenario, "w2", whole(50_000), Money::ZERO)
            .set_on::<w2s::Owner>("w2s/w2", EntityId::new("p2").unwrap())
            .set_on::<w2s::SocialSecurityWithheld>("w2s/w1", whole(first))
            .set_on::<w2s::MedicareWithheld>("w2s/w2", whole(second));
        let scenario = resident(scenario);
        assert_eq!(dollars::<TotalDeductions>(&scenario), whole(both));
    }
}

#[test]
fn half_of_the_rent_is_deducted() {
    for year in YEARS {
        for (rent, deducted) in [
            (0, 0),
            (1, 1),
            (7_998, 3_999),
            (8_000, 4_000),
            (8_002, 4_000),
            (24_000, 4_000),
        ] {
            let scenario = commuter(year).set::<massachusetts::Rent>(whole(rent));
            assert_eq!(
                dollars::<RentDeduction>(&scenario),
                whole(deducted),
                "{rent}"
            );
        }
    }
}

#[test]
fn gifts_count_without_itemizing() {
    let money = with_deduction(commuter(2025), "d1", DeductionKind::GiftOfMoney, whole(300));
    assert_eq!(dollars::<OtherDeductions>(&money), whole(300));
    assert_eq!(money.eval::<needs::ScheduleY>(), Ok(true));
    let things = with_deduction(money, "d2", DeductionKind::GiftOfThings, whole(100));
    assert_eq!(
        things.blocked::<OtherDeductions>(),
        ["facts.massachusetts.gave_other_things of return/r1"]
    );
    let clothes = things.clone().set::<massachusetts::GaveOtherThings>(false);
    assert_eq!(dollars::<OtherDeductions>(&clothes), whole(300));
    // A gift doesn't lower the income that decides whether there is no tax.
    assert_eq!(dollars::<Agi>(&clothes), whole(60_120));
    stops(
        &things.set::<massachusetts::GaveOtherThings>(true),
        "gave_other_things",
    );
}

#[test]
fn penalties_and_student_loans_lower_agi() {
    let scenario =
        with_student_loan(commuter(2025), "s1", whole(700))
            .set_on::<interest_forms::EarlyWithdrawalPenalty>("interest_forms/i1", whole(20));
    assert_eq!(dollars::<OtherDeductions>(&scenario), whole(720));
    assert_eq!(dollars::<Agi>(&scenario), whole(59_400));
    // In 2023 the interest that isn't taxed is still part of it.
    assert_eq!(dollars::<Agi>(&commuter(2023)), whole(60_120));
}

#[test]
fn exemptions_for_age_and_blindness() {
    for year in YEARS {
        let turns_65 = year - 64;
        let on = |month, day, plus: u16| {
            commuter(year)
                .set::<facts::person::BirthDate>(
                    Date::new(turns_65 - 1 + plus, month, day).unwrap(),
                )
                .set::<massachusetts::HasHighHousingCosts>(false)
        };
        assert_eq!(dollars::<TotalExemptions>(&on(12, 31, 0)), whole(5_100));
        stops(&on(1, 1, 1), "unclear_age");
        assert_eq!(dollars::<TotalExemptions>(&on(1, 2, 1)), whole(4_400));
    }
    let mut couple = couple(commuter(2025)).set::<massachusetts::HasHighHousingCosts>(false);
    for person in ["person/p1", "person/p2"] {
        let born = Date::new(1950, 6, 1).unwrap();
        couple = couple
            .set_on::<facts::person::BirthDate>(person, born)
            .set_on::<facts::person::Blind>(person, true);
    }
    // 8,800 + 2 of 700 + 2 of 2,200.
    assert_eq!(dollars::<TotalExemptions>(&couple), whole(14_600));
    assert_eq!(couple.eval::<PeopleOver65>(), Ok(2));
    assert_eq!(couple.eval::<BlindPeople>(), Ok(2));
    assert_eq!(couple.eval::<FamilySize>(), Ok(2));
}

#[test]
fn medical_costs_only_count_when_itemized() {
    let medical = with_deduction(commuter(2025), "d1", DeductionKind::Medical, whole(40_000));
    // 7.5% of 60,120 is 4,509.
    assert_eq!(dollars::<MedicalExemption>(&medical), whole(35_491));
    let little = with_deduction(commuter(2025), "d1", DeductionKind::Medical, whole(5_000));
    let little = little.set::<facts::FederalDeduction>(facts::FederalDeduction::Standard);
    assert_eq!(dollars::<MedicalExemption>(&little), Money::ZERO);
}

// The reviewer's example. The 2024 standard deduction is 14,600, and 7.5% of 60,120 is 4,509.
#[test]
fn itemizing_less_for_the_medical_exemption() {
    let with = |medical: i64| {
        let scenario = with_deduction(commuter(2024), "d1", DeductionKind::Medical, whole(medical));
        with_state_tax(scenario, whole(2_500))
    };
    let example = with(16_509);
    assert_eq!(dollars::<us::ItemizedDeductions>(&example), whole(14_500));
    let choose = |choice| example.clone().set::<facts::FederalDeduction>(choice);
    let standard = choose(facts::FederalDeduction::Standard);
    let itemized = choose(facts::FederalDeduction::Itemized);
    assert_eq!(dollars::<MedicalExemption>(&standard), Money::ZERO);
    assert_eq!(dollars::<MedicalExemption>(&itemized), whole(12_000));
    // 5% of 12,000.
    assert_eq!(
        dollars::<TotalTax>(&standard) - dollars::<TotalTax>(&itemized),
        whole(600)
    );
}

#[test]
fn excess_exemptions_lower_interest_and_then_gains() {
    // Income after deductions is 3,000, so 1,400 of the exemption is left.
    for (interest, gains, on_interest, on_gains) in [
        (0, 0, 0, 0),
        (1_399, 0, 1_399, 0),
        (1_400, 500, 1_400, 0),
        (1_401, 500, 1_400, 0),
        (1_000, 399, 1_000, 399),
        (1_000, 400, 1_000, 400),
        (1_000, 401, 1_000, 400),
    ] {
        let scenario = commuter(2025)
            .set::<Income>(whole(3_000))
            .set::<InterestAndDividends>(whole(interest))
            .set::<us::CapitalGainDistributions>(whole(gains));
        assert_eq!(
            dollars::<ExemptionsOnInterest>(&scenario),
            whole(on_interest)
        );
        assert_eq!(dollars::<ExemptionsOnGains>(&scenario), whole(on_gains));
        assert_eq!(
            dollars::<TaxableIncome>(&scenario),
            whole(interest - on_interest)
        );
        assert_eq!(dollars::<TaxedGains>(&scenario), whole(gains - on_gains));
        assert_eq!(
            scenario.eval::<UsesExcessExemptions>(),
            Ok(on_interest + on_gains > 0)
        );
    }
    // Nothing is left over when income uses up the whole exemption.
    let scenario = commuter(2025)
        .set::<Income>(whole(4_400))
        .set::<InterestAndDividends>(whole(100));
    assert_eq!(dollars::<ExemptionsOnInterest>(&scenario), Money::ZERO);
}

#[test]
fn interest_and_dividends() {
    let scenario = with_interest(commuter(2025), "i2", whole(300), whole(40));
    let scenario = from_bank(scenario, "i2", false);
    let scenario = with_dividends(scenario, "v1")
        .set_on::<dividend_forms::Ordinary>("dividend_forms/v1", whole(1_000))
        .set_on::<dividend_forms::CapitalGain>("dividend_forms/v1", whole(250));
    assert_eq!(
        scenario.blocked::<InterestAndDividends>(),
        ["facts.massachusetts.has_bond_fund_dividends of return/r1"]
    );
    let funds = scenario
        .clone()
        .set::<massachusetts::HasBondFundDividends>(true);
    assert_eq!(
        funds.blocked::<InterestAndDividends>(),
        ["facts.massachusetts.bond_fund_dividends of return/r1"]
    );
    let from_bonds = |cents| {
        funds
            .clone()
            .set::<massachusetts::BondFundDividends>(Money::cents(cents))
    };
    // 1,460, less 120 from a Massachusetts bank and 40 from US bonds.
    for (cents, part) in [(0, 0), (25_049, 250), (25_050, 251), (100_000, 1_000)] {
        let scenario = from_bonds(cents);
        assert_eq!(dollars::<BondFundDividends>(&scenario), whole(part));
        assert_eq!(dollars::<ExemptBondIncome>(&scenario), whole(40 + part));
        assert_eq!(
            dollars::<InterestAndDividends>(&scenario),
            whole(1_300 - part)
        );
    }
    stops(&from_bonds(100_001), "bond_fund_dividends");
    for year in YEARS {
        let with = |cents| {
            with_dividends(commuter(year), "v1")
                .set_on::<dividend_forms::Ordinary>("dividend_forms/v1", whole(1_000))
                .set::<massachusetts::HasBondFundDividends>(true)
                .set::<massachusetts::BondFundDividends>(Money::cents(cents))
        };
        let taxed = |cents| dollars::<InterestAndDividends>(&with(cents));
        assert_eq!(taxed(0) - taxed(40_050), whole(401), "{year}");
        stops(&with(100_001), "bond_fund_dividends");
    }
    let scenario = scenario.set::<massachusetts::HasBondFundDividends>(false);
    assert_eq!(dollars::<AllInterestAndDividends>(&scenario), whole(1_460));
    assert_eq!(dollars::<BankInterest>(&scenario), whole(120));
    assert_eq!(dollars::<UsBondInterest>(&scenario), whole(40));
    assert_eq!(dollars::<InterestAndDividends>(&scenario), whole(1_300));
    // 5% of 250 is 12.50.
    assert_eq!(dollars::<GainsTax>(&scenario), whole(13));
    assert_eq!(scenario.eval::<needs::ScheduleB>(), Ok(true));
    assert_eq!(scenario.eval::<needs::ScheduleD>(), Ok(true));
    // Interest on US bonds alone isn't taxed, but still has to be shown.
    let bonds = with_interest(filer(2025), "i1", Money::ZERO, whole(40));
    let bonds = resident(bonds);
    assert_eq!(dollars::<InterestAndDividends>(&bonds), Money::ZERO);
    assert_eq!(bonds.eval::<needs::ScheduleB>(), Ok(true));
}

#[test]
fn the_tax_table_and_the_rate() {
    for year in YEARS {
        // Copied from the printed table, up to 24,000.
        for (taxable, tax) in [
            (0, 0),
            (9, 0),
            (10, 1),
            (50, 1),
            (51, 4),
            (100, 4),
            (101, 6),
            (4_000, 199),
            (4_001, 201),
            (23_950, 1_196),
            (23_951, 1_199),
            (24_000, 1_199),
            (24_001, 1_200),
            (24_010, 1_201),
            (100_000, 5_000),
        ] {
            let scenario = commuter(year).set::<TaxableIncome>(whole(taxable));
            assert_eq!(
                dollars::<IncomeTax>(&scenario),
                whole(tax),
                "{year} {taxable}"
            );
        }
    }
}

#[test]
fn no_tax_and_the_limited_credit() {
    for year in YEARS {
        for (joint, no_tax, limit) in [(false, 8_000, 14_000), (true, 16_400, 28_700)] {
            let status = |agi| {
                let scenario = commuter(year).set::<Agi>(whole(agi));
                let scenario = if joint { couple(scenario) } else { scenario };
                scenario.set::<IncomeTax>(whole(5_000))
            };
            for agi in [no_tax - 1, no_tax] {
                assert_eq!(status(agi).eval::<NoTaxStatus>(), Ok(true));
                assert_eq!(dollars::<TotalTax>(&status(agi)), Money::ZERO);
                assert_eq!(dollars::<LimitedIncomeCredit>(&status(agi)), Money::ZERO);
            }
            // 10% of $1 is ten cents, so the credit is 4,999.90.
            assert_eq!(status(no_tax + 1).eval::<NoTaxStatus>(), Ok(false));
            assert_eq!(
                dollars::<LimitedIncomeCredit>(&status(no_tax + 1)),
                whole(5_000)
            );
            let over = (limit - no_tax) / 10;
            for agi in [limit - 10, limit] {
                let credit = 5_000 - (agi - no_tax) / 10;
                assert_eq!(dollars::<LimitedIncomeCredit>(&status(agi)), whole(credit));
            }
            assert_eq!(dollars::<TotalTax>(&status(limit)), whole(over));
            assert_eq!(
                dollars::<LimitedIncomeCredit>(&status(limit + 1)),
                Money::ZERO
            );
        }
    }
    // The credit is never less than zero.
    for (tax, credit) in [(299, 0), (300, 0), (301, 1)] {
        let scenario = commuter(2025)
            .set::<Agi>(whole(11_000))
            .set::<IncomeTax>(whole(tax));
        assert_eq!(dollars::<LimitedIncomeCredit>(&scenario), whole(credit));
    }
}

#[test]
fn low_wages() {
    // 8,000 - 4,400 = 3,600, but there is no tax.
    let scenario = wages_only(2025, 8_000);
    assert_eq!(dollars::<TaxableIncome>(&scenario), whole(3_600));
    assert_eq!(dollars::<TaxBeforeCredits>(&scenario), Money::ZERO);
    // 9,000 - 4,400 = 4,600, whose tax is 229. The credit leaves 10% of 1,000.
    let scenario = wages_only(2025, 9_000);
    assert_eq!(dollars::<TaxBeforeCredits>(&scenario), whole(229));
    assert_eq!(dollars::<LimitedIncomeCredit>(&scenario), whole(129));
    assert_eq!(dollars::<TaxAfterCredits>(&scenario), whole(100));
}

fn pensioner(source: MassachusettsSource, ira: bool) -> Scenario {
    let about = "retirement_forms/r1";
    with_retirement(commuter(2025), "r1", whole(20_000))
        .set_on::<facts::retirement_forms::Ira>(about, ira)
        .set_on::<facts::retirement_forms::MassachusettsSource>(about, source)
        .set::<facts::person::HasTaxedIraMoney>(false)
}

#[test]
fn retirement_money() {
    use MassachusettsSource::{GovernmentPension, NeverTaxed, SomethingElse};
    let private = pensioner(NeverTaxed, false);
    assert_eq!(dollars::<Pensions>(&private), whole(20_000));
    assert_eq!(dollars::<Income>(&private), whole(80_120));
    assert_eq!(private.eval::<needs::ScheduleX>(), Ok(false));
    let ira = pensioner(NeverTaxed, true);
    assert_eq!(dollars::<Pensions>(&ira), Money::ZERO);
    assert_eq!(dollars::<IraDistributions>(&ira), whole(20_000));
    assert_eq!(ira.eval::<needs::ScheduleX>(), Ok(true));
    let public = pensioner(GovernmentPension, false);
    assert_eq!(dollars::<Income>(&public), whole(60_120));
    stops(&pensioner(GovernmentPension, true), "unclear_retirement");
    stops(&pensioner(SomethingElse, false), "unclear_retirement");
    stops(&pensioner(SomethingElse, true), "unclear_retirement");
    // Money moved straight to another plan isn't taxed, so nobody is asked where it is from.
    let moved = with_retirement(commuter(2025), "r1", whole(20_000))
        .set_on::<facts::retirement_forms::Code>(
            "retirement_forms/r1",
            RetirementCode::DirectRolloverG,
        )
        .set_on::<facts::retirement_forms::Taxable>("retirement_forms/r1", Money::ZERO);
    assert_eq!(dollars::<Income>(&moved), whole(60_120));
}

#[test]
fn unemployment_is_taxed_and_social_security_is_not() {
    let scenario =
        with_benefits(commuter(2025), "b1", whole(12_000)).set::<facts::HasUnusualBenefits>(false);
    assert_eq!(dollars::<Income>(&scenario), whole(60_120));
    let scenario = with_unemployment(commuter(2025), "u1", whole(5_000))
        .set_on::<unemployment_forms::State>("unemployment_forms/u1", State::MA)
        .set_on::<unemployment_forms::StateWithheld>("unemployment_forms/u1", whole(250));
    assert_eq!(dollars::<Income>(&scenario), whole(65_120));
    assert_eq!(dollars::<OtherWithheld>(&scenario), whole(250));
    assert_eq!(dollars::<TotalWithheld>(&scenario), whole(3_150));
    assert_eq!(scenario.eval::<needs::Schedule62Wh>(), Ok(true));
}

// Nobody is asked about the state or the payer's number of a form without any tax withheld.
#[test]
fn tax_withheld_from_interest_and_dividends_counts() {
    for year in YEARS {
        let (i1, v1) = ("interest_forms/i1", "dividend_forms/v1");
        let base = with_dividends(commuter(year), "v1");
        assert_eq!(base.blocked::<Refund>(), Vec::<String>::new());
        assert_eq!(dollars::<OtherWithheld>(&base), Money::ZERO);
        let withheld = base
            .set_on::<interest_forms::StateWithheld>(i1, Money::cents(10_030))
            .set_on::<dividend_forms::StateWithheld>(v1, Money::cents(2_030));
        let blocked = withheld.blocked::<Refund>().join(" ");
        assert!(
            blocked.contains("facts.interest_forms.withheld_state"),
            "{blocked}"
        );
        assert!(
            blocked.contains("facts.dividend_forms.withheld_state"),
            "{blocked}"
        );
        let known = withheld
            .set_on::<interest_forms::WithheldState>(i1, State::MA)
            .set_on::<dividend_forms::WithheldState>(v1, State::MA);
        // 100.30 + 20.30 = 120.60. From 2025 each is rounded first, for its row on Schedule 62-WH.
        let total = if year < 2025 { 121 } else { 120 };
        assert_eq!(dollars::<OtherWithheld>(&known), whole(total));
        assert_eq!(known.blocked::<Refund>(), Vec::<String>::new());
    }
}

#[test]
fn withheld_cents_are_added_before_rounding() {
    let with_cents = |cents| {
        let scenario = with_w2(commuter(2025), "w2", Money::ZERO, Money::ZERO);
        let scenario = with_state(scenario, "w2/s1", State::MA, 0, Money::cents(cents));
        let scenario = with_w2(scenario, "w3", Money::ZERO, Money::ZERO);
        with_state(scenario, "w3/s1", State::MA, 0, Money::cents(cents))
    };
    for (cents, extra) in [(24, 0), (25, 1), (49, 1), (74, 1), (75, 2)] {
        let withheld = dollars::<WagesWithheld>(&with_cents(cents));
        assert_eq!(withheld, whole(2_900 + extra), "{cents}");
    }
}

#[test]
fn payments_made_directly() {
    let scenario = commuter(2025).set::<facts::MadeOtherPayments>(true);
    let missing = scenario.blocked::<TotalPayments>();
    for name in ["refund_applied", "estimated_payments", "extension_payment"] {
        let fact = format!("facts.massachusetts.{name} of return/r1");
        assert!(missing.contains(&fact), "{missing:?}");
    }
    let scenario = scenario
        .set::<massachusetts::RefundApplied>(whole(10))
        .set::<massachusetts::EstimatedPayments>(whole(200))
        .set::<massachusetts::ExtensionPayment>(whole(3_000));
    assert_eq!(dollars::<TotalPayments>(&scenario), whole(6_110));
    let owes = scenario.set::<TotalTax>(whole(6_111));
    assert_eq!(dollars::<AmountOwed>(&owes), whole(1));
    assert_eq!(dollars::<Refund>(&owes), Money::ZERO);
}

/// Adds pay that Rhode Island taxed, which is part of the wages on the same W-2.
fn taxed_elsewhere(scenario: Scenario, pay: i64, tax: i64) -> Scenario {
    taxed_in(scenario, "s2", State::RI, pay, tax)
}

/// The same for any state. The row on the W-2 and the entry for the state have the same name.
fn taxed_in(scenario: Scenario, row: &str, state: State, pay: i64, tax: i64) -> Scenario {
    let entry = format!("other_states/{row}");
    with_state(scenario, &format!("w1/{row}"), state, pay, whole(300))
        .set::<HadOtherStateTax>(true)
        .set::<elsewhere::Complete>(true)
        .add(&entry)
        .set_on::<elsewhere::Owner>(&entry, EntityId::new("p1").unwrap())
        .set_on::<elsewhere::State>(&entry, state)
        .set_on::<elsewhere::IsUnusual>(&entry, false)
        .set_on::<elsewhere::Pay>(&entry, whole(pay))
        .set_on::<elsewhere::TaxBeforeCredits>(&entry, whole(tax))
}

#[test]
fn several_states_share_one_limit() {
    for year in YEARS {
        let limit = |scenario: &Scenario| dollars::<other_states::Limit>(scenario);
        let credit = |scenario: &Scenario| dollars::<OtherJurisdictionCredit>(scenario);
        let first = limit(&taxed_in(commuter(year), "s2", State::RI, 10_000, 0));
        let second = limit(&taxed_in(commuter(year), "s3", State::CT, 20_000, 0));
        assert!(first > whole(100));
        let two = |over: Money, under: Money| {
            let one = taxed_in(commuter(year), "s2", State::RI, 10_000, 0);
            taxed_in(one, "s3", State::CT, 20_000, 0)
                .set_on::<elsewhere::TaxBeforeCredits>("other_states/s2", over)
                .set_on::<elsewhere::TaxBeforeCredits>("other_states/s3", under)
        };
        let both = limit(&two(Money::ZERO, Money::ZERO));
        assert!((first + second - both).max(both - first - second) <= whole(1));
        // Rhode Island charged 50 more than its own share of the limit, and Connecticut less. What
        // Connecticut leaves is used up first, as in the example in Directive 93-2.
        let over = first + whole(50);
        for (under, expected) in [
            (both - over - whole(1), both - whole(1)),
            (both - over, both),
            (both - over + whole(1), both),
            (second + whole(500), both),
            (Money::ZERO, over),
        ] {
            let scenario = two(over, under);
            assert_eq!(credit(&scenario), expected);
            assert!(scenario.blocked::<Refund>().is_empty());
        }
        // Box 1 is 60,000, so these two can't have taxed different pay.
        let same = taxed_in(
            taxed_in(commuter(year), "s2", State::RI, 30_000, 100),
            "s3",
            State::CT,
            30_001,
            100,
        );
        assert_eq!(same.blocked::<Refund>(), [gap("other_state")]);
        let twice = taxed_in(
            taxed_in(commuter(year), "s2", State::RI, 10_000, 100),
            "s3",
            State::RI,
            10_000,
            100,
        );
        assert_eq!(twice.blocked::<Refund>(), [gap("other_state")]);
        // Other pay can hide that two states taxed the same. Then the W-2 shows it.
        let more = with_w2(commuter(year), "w2", whole(50_000), Money::ZERO);
        let more = taxed_in(more, "s2", State::RI, 50_000, 100);
        let hidden = taxed_in(more, "s3", State::CT, 50_000, 100);
        assert_eq!(hidden.eval_on::<w2::TaxedTwice>("w2s/w1"), Ok(true));
        assert_eq!(hidden.eval::<other_states::Overlap>(), Ok(true));
        let empty = with_state(commuter(year), "w1/s2", State::RI, 10_000, Money::ZERO)
            .set::<HadOtherStateTax>(true)
            .set::<elsewhere::Complete>(true);
        assert_eq!(empty.blocked::<Refund>(), [gap("other_state")]);
    }
}

#[test]
fn tax_charged_by_another_state_is_a_credit() {
    for year in YEARS {
        let base = commuter(year);
        let before = dollars::<TaxAfterCredits>(&base);
        let taxed = dollars::<IncomeAfterExemptions>(&base);
        let all = dollars::<other_states::AllIncome>(&taxed_elsewhere(commuter(year), 20_000, 0));
        let at = |tax| taxed_elsewhere(commuter(year), 20_000, tax);
        // 5% of the part of income after exemptions that 20,000 is of all income.
        let limit = taxed
            .share(whole(5), whole(100), RoundTo::Dollar, Rounding::HalfUp)
            .unwrap()
            .share(whole(20_000), all, RoundTo::Dollar, Rounding::HalfUp)
            .unwrap();
        assert!(limit > whole(500));
        for (tax, credit) in [
            (Money::ZERO, Money::ZERO),
            (limit - whole(1), limit - whole(1)),
            (limit, limit),
            (limit + whole(1), limit),
        ] {
            let scenario = taxed_elsewhere(commuter(year), 20_000, 0)
                .set_on::<elsewhere::TaxBeforeCredits>("other_states/s2", tax);
            assert_eq!(dollars::<OtherJurisdictionCredit>(&scenario), credit);
            assert_eq!(dollars::<TaxAfterCredits>(&scenario), before - credit);
            assert_eq!(
                scenario.eval::<needs::ScheduleOjc>(),
                Ok(credit != Money::ZERO)
            );
        }
        let stopped = [gap("other_state")];
        assert!(at(100).blocked::<Refund>().is_empty());
        for scenario in [
            at(100).set_on::<elsewhere::State>("other_states/s2", State::MA),
            at(100).set_on::<elsewhere::Pay>("other_states/s2", whole(60_001)),
            at(100).set_on::<states::Wages>("w2s.states/w1/s2", whole(60_001)),
        ] {
            assert_eq!(scenario.blocked::<Refund>(), stopped);
        }
    }
}

#[test]
fn exempt_bank_interest_counted_toward_the_limit_in_2023() {
    for (year, all) in [(2023, 60_100), (2024, 60_100), (2025, 60_100)] {
        let scenario = with_interest(
            taxed_elsewhere(wages_only(year, 60_000), 20_000, 5_000),
            "i1",
            whole(100),
            Money::ZERO,
        );
        let scenario = from_bank(scenario, "i1", true);
        assert_eq!(
            dollars::<other_states::AllIncome>(&scenario),
            whole(all),
            "{year}"
        );
        let line_10 = if year == 2023 { 60_000 } else { 60_100 };
        assert_eq!(dollars::<Income>(&scenario), whole(line_10), "{year}");
    }
}

#[test]
fn a_state_without_an_income_tax_changes_nothing() {
    let scenario = with_state(commuter(2025), "w1/s2", State::NH, 0, Money::ZERO);
    assert_eq!(
        scenario.blocked::<Refund>(),
        ["facts.had_other_state_tax of return/r1"]
    );
    let none = scenario.set::<HadOtherStateTax>(false);
    assert_eq!(
        dollars::<TotalTax>(&none),
        dollars::<TotalTax>(&commuter(2025))
    );
    assert!(commuter(2025).blocked::<Refund>().is_empty());
}

#[test]
fn what_we_cannot_handle_stops_the_return() {
    for year in YEARS {
        let base = || commuter(year);
        let person = "person/p1";
        stops(
            &base().set_on::<facts::person::HomeState>(person, facts::HomeState::MoreThanOne),
            "not_resident_all_year",
        );
        stops(
            &base().set_on::<massachusetts_person::HealthInsurance>(
                person,
                HealthInsurance::NotAllYear,
            ),
            "not_insured_all_year",
        );
        stops(
            &base().set::<massachusetts::HasOtherDeductions>(true),
            "other_deductions",
        );
        stops(
            &base().set::<massachusetts::HasOtherCredits>(true),
            "other_credits",
        );
        stops(&base().set::<massachusetts::OwesUseTax>(true), "use_tax");
        stops(
            &taxed_elsewhere(base(), 10_000, 400)
                .set_on::<elsewhere::IsUnusual>("other_states/s2", true),
            "other_state",
        );
        let interest = "interest_forms/i1";
        stops(
            &base().set_on::<interest_forms::TaxExemptInterest>(interest, whole(1)),
            "tax_exempt_interest",
        );
        stops(
            &base()
                .set_on::<interest_forms::StateWithheld>(interest, whole(1))
                .set_on::<interest_forms::WithheldState>(interest, State::NH),
            "other_state",
        );
        let dividends = with_dividends(base(), "v1");
        stops(
            &dividends
                .clone()
                .set_on::<dividend_forms::ExemptInterest>("dividend_forms/v1", whole(1)),
            "tax_exempt_interest",
        );
        stops(
            &dividends
                .set_on::<dividend_forms::StateWithheld>("dividend_forms/v1", whole(1))
                .set_on::<dividend_forms::WithheldState>("dividend_forms/v1", State::NY),
            "other_state",
        );
        assert_eq!(base().blocked::<Refund>(), Vec::<String>::new());
    }
}

#[test]
fn someone_under_18_stops_the_return() {
    for year in YEARS {
        let young = |born, month, day| {
            let date = Date::new(born, month, day).unwrap();
            let scenario = commuter(year).set::<facts::person::BirthDate>(date);
            scenario.eval::<found::YoungFiler>()
        };
        assert_eq!(young(year - 19, 12, 31), Ok(false));
        assert_eq!(young(year - 18, 1, 1), Ok(true));
    }
}

#[test]
fn family_leave_from_two_employers() {
    for (year, limit) in [(2023, 50_944), (2024, 77_556), (2025, 81_006)] {
        let paid = |cents, jobs: u32| {
            let leave = Box14Kind::FamilyLeaveInsurance;
            let scenario = with_other(commuter(year), "w1/o1", leave, Money::cents(cents));
            if jobs == 1 {
                return scenario;
            }
            let scenario = with_w2(scenario, "w2", Money::ZERO, Money::ZERO);
            with_other(scenario, "w2/o1", leave, Money::cents(1))
        };
        let found = |scenario: Scenario| scenario.eval::<found::OverpaidFamilyLeave>();
        assert_eq!(found(paid(limit - 2, 2)), Ok(false));
        assert_eq!(found(paid(limit - 1, 2)), Ok(false));
        assert_eq!(found(paid(limit, 2)), Ok(true));
        assert_eq!(found(paid(limit + 1, 1)), Ok(false));
        stops(&paid(limit, 2), "overpaid_family_leave");
    }
}

#[test]
fn the_surtax_stops_the_return() {
    for (year, threshold) in [(2023, 1_000_000), (2024, 1_053_750), (2025, 1_083_150)] {
        let taxable = |amount| {
            commuter(year)
                .set::<TaxableIncome>(whole(amount))
                .set::<us::CapitalGainDistributions>(whole(100))
        };
        for (amount, over) in [(-101, false), (-100, false), (-99, true)] {
            let scenario = taxable(threshold + amount);
            assert_eq!(
                scenario.eval::<found::Surtax>(),
                Ok(over),
                "{year} {amount}"
            );
        }
        stops(&taxable(threshold), "surtax");
    }
}

#[test]
fn housing_costs_are_only_asked_about_at_65() {
    let old = commuter(2025).set::<facts::person::BirthDate>(Date::new(1950, 6, 1).unwrap());
    assert_eq!(
        old.blocked::<TotalPayments>(),
        ["facts.massachusetts.has_high_housing_costs of return/r1"]
    );
    stops(
        &old.set::<massachusetts::HasHighHousingCosts>(true),
        "senior_credit",
    );
}

#[test]
fn federal_gaps_that_matter_here() {
    for status in [
        FilingStatus::MarriedSeparate,
        FilingStatus::HeadOfHousehold,
        FilingStatus::SurvivingSpouse,
    ] {
        let blocked = commuter(2025)
            .set::<FilingStatus>(status)
            .blocked::<Refund>();
        assert!(blocked.contains(&"unsupported us.unhandled.other_status of return/r1".into()));
    }
    let blocked = commuter(2025)
        .set::<facts::SomeoneDied>(true)
        .blocked::<Refund>();
    let gap = "unsupported us.unhandled.someone_died of return/r1".to_owned();
    assert!(blocked.contains(&gap), "{blocked:?}");
}

#[test]
fn the_form_only_asks_about_the_insurance_someone_had() {
    use HealthInsurance::{Medicare, OtherProgram, Private, Several, TwoPrivate};
    let with = |year, kind| commuter(year).set::<massachusetts_person::HealthInsurance>(kind);
    let missing = |scenario: &Scenario| {
        [
            scenario.blocked::<person::Insurer>(),
            scenario.blocked::<person::SubscriberNumber>(),
            scenario.blocked::<person::SecondInsurer>(),
            scenario.blocked::<person::SecondSubscriberNumber>(),
        ]
        .map(|blocked| usize::from(!blocked.is_empty()))
    };
    for (kind, asked, private) in [
        (Private, [1, 1, 0, 0], true),
        (TwoPrivate, [1, 1, 1, 1], true),
        (OtherProgram, [1, 0, 0, 0], false),
        (Medicare, [0, 0, 0, 0], false),
    ] {
        let scenario = with(2025, kind);
        assert_eq!(missing(&scenario), asked, "{kind:?}");
        assert_eq!(scenario.eval::<person::HasPrivateInsurance>(), Ok(private));
        assert_eq!(scenario.eval::<person::InsuredAllYear>(), Ok(true));
        assert_eq!(scenario.blocked::<Refund>(), Vec::<String>::new());
    }
    stops(&with(2025, Several), "mixed_insurance");
    assert!(
        !with(2023, Private)
            .blocked::<person::InsurerId>()
            .is_empty()
    );
    assert!(
        with(2023, Private)
            .blocked::<person::SecondInsurerId>()
            .is_empty()
    );
    assert!(
        !with(2023, TwoPrivate)
            .blocked::<person::SecondInsurerId>()
            .is_empty()
    );
}

#[test]
fn unemployment_is_listed_when_tax_was_withheld() {
    let form = "unemployment_forms/u1";
    let with = |withheld| {
        with_unemployment(commuter(2025), "u1", whole(5_000))
            .set_on::<unemployment_forms::State>(form, State::MA)
            .set_on::<unemployment_forms::StateWithheld>(form, Money::cents(withheld))
    };
    assert_eq!(
        with(0).eval_on::<unemployment_form::Payer>(form),
        Ok(String::new())
    );
    assert_eq!(
        with(5_050).eval_on::<unemployment_form::Withheld>(form),
        Ok(whole(51))
    );
    assert!(
        with(5_050)
            .eval_on::<unemployment_form::PayerId>(form)
            .is_err()
    );
}

#[test]
fn a_dollar_each_for_campaigns() {
    let gives = |first, second| {
        couple(commuter(2025))
            .set_on::<massachusetts_person::GivesToCampaignFund>("person/p1", first)
            .set_on::<massachusetts_person::GivesToCampaignFund>("person/p2", second)
            .eval::<CampaignFundGifts>()
    };
    assert_eq!(
        [gives(false, false), gives(false, true), gives(true, true)],
        [Ok(0), Ok(1), Ok(2)]
    );
}

mod business;
mod families;
