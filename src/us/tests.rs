//! Tests of the federal rules together. Every person and form here is invented.

use super::*;
use crate::engine::{Date, EntityId, Fact, RoundTo, Rounding};
use crate::facts::w2s::{coded, other};
use crate::facts::{
    self, Box14Kind, DeductionKind, FilingStatus, RetirementCode, RetirementSource, W2Code,
    benefit_forms, broker_forms, deductions, dividend_forms, interest_forms, mortgages, person,
    retirement_forms, student_loans, unemployment_forms, w2s,
};
use crate::scenario::Scenario;

const YEARS: std::ops::RangeInclusive<u16> = 2023..=2025;

fn id(text: &str) -> EntityId {
    EntityId::new(text).unwrap()
}

/// Someone born in 1990 with nothing unusual, who has listed no forms yet.
pub fn filer(year: u16) -> Scenario {
    Scenario::new(year)
        .set::<FilingStatus>(FilingStatus::Single)
        .set::<facts::SomeoneDied>(false)
        .set::<facts::HasDependents>(false)
        .set::<facts::HasOtherIncome>(false)
        .set::<facts::HasSelfEmployment>(false)
        .set::<facts::HasCapitalLossCarryover>(false)
        .set::<facts::HadDigitalAssets>(false)
        .set::<facts::HasAdjustments>(false)
        .set::<facts::PutMoneyInIra>(false)
        .set::<facts::PaidForCollege>(false)
        .set::<facts::HadHsa>(false)
        .set::<facts::HadTips>(false)
        .set::<facts::HadOvertime>(false)
        .set::<facts::PaidCarLoanInterest>(false)
        .set::<facts::HasOtherCredits>(false)
        .set::<facts::HadMarketplaceInsurance>(false)
        .set::<facts::OwesOtherTaxes>(false)
        .set::<facts::MadeOtherPayments>(false)
        .set::<facts::KeptIncentiveStock>(false)
        .set::<facts::TransferredVehicleCredit>(false)
        .set::<facts::HadForeignAccount>(false)
        .set::<facts::HasForeignTrust>(false)
        .set::<facts::HasLargeForeignAssets>(false)
        .set::<facts::HasForeignFundOrCompany>(false)
        .set::<w2s::Complete>(true)
        .set::<interest_forms::Complete>(true)
        .set::<dividend_forms::Complete>(true)
        .set::<broker_forms::Complete>(true)
        .set::<retirement_forms::Complete>(true)
        .set::<benefit_forms::Complete>(true)
        .set::<unemployment_forms::Complete>(true)
        .set::<student_loans::Complete>(true)
        .set::<mortgages::Complete>(true)
        .set::<deductions::Complete>(true)
        .with_ordinary_person("person/p1")
}

impl Scenario {
    /// Answers the questions about a person who was born in 1990 and has nothing unusual.
    fn with_ordinary_person(self, about: &str) -> Self {
        self.set_on::<person::BirthDate>(about, Date::new(1990, 6, 15).unwrap())
            .set_on::<person::Blind>(about, false)
            .set_on::<person::CanBeClaimed>(about, false)
            .set_on::<person::SsnValidForWork>(about, true)
            .set_on::<person::NonresidentAlien>(about, false)
            .set_on::<person::HadChurchPay>(about, false)
            .set_on::<person::HadForeignGovernmentPay>(about, false)
    }
}

/// Adds an ordinary spouse, `p2`, and files jointly.
pub fn married(scenario: Scenario) -> Scenario {
    scenario
        .set::<FilingStatus>(FilingStatus::MarriedJoint)
        .add("person/p2")
        .with_ordinary_person("person/p2")
}

/// Adds a W-2 with every other box blank, and nothing in boxes 12 and 14 to 20.
pub fn with_w2(scenario: Scenario, name: &str, wages: Money, withheld: Money) -> Scenario {
    let about = &format!("w2s/{name}");
    let blank = Money::ZERO;
    scenario
        .add(about)
        .set_on::<w2s::Owner>(about, id("p1"))
        .set_on::<w2s::Wages>(about, wages)
        .set_on::<w2s::FederalWithheld>(about, withheld)
        .set_on::<w2s::SocialSecurityWages>(about, wages)
        .set_on::<w2s::SocialSecurityWithheld>(about, blank)
        .set_on::<w2s::MedicareWages>(about, wages)
        .set_on::<w2s::MedicareWithheld>(about, blank)
        .set_on::<w2s::AllocatedTips>(about, blank)
        .set_on::<w2s::DependentCareBenefits>(about, blank)
        .set_on::<w2s::NonqualifiedPlans>(about, blank)
        .set_on::<w2s::StatutoryEmployee>(about, false)
        .set_on::<w2s::coded::Complete>(about, true)
        .set_on::<w2s::other::Complete>(about, true)
        .set_on::<w2s::states::Complete>(about, true)
        .set_on::<w2s::localities::Complete>(about, true)
}

/// Adds interest with every box blank other than these.
pub fn with_interest(scenario: Scenario, name: &str, bank: Money, us_bonds: Money) -> Scenario {
    let about = &format!("interest_forms/{name}");
    let blank = Money::ZERO;
    scenario
        .add(about)
        .set_on::<interest_forms::Owner>(about, id("p1"))
        .set_on::<interest_forms::Interest>(about, bank)
        .set_on::<interest_forms::EarlyWithdrawalPenalty>(about, blank)
        .set_on::<interest_forms::UsBondInterest>(about, us_bonds)
        .set_on::<interest_forms::FederalWithheld>(about, blank)
        .set_on::<interest_forms::InvestmentExpenses>(about, blank)
        .set_on::<interest_forms::ForeignTax>(about, blank)
        .set_on::<interest_forms::TaxExemptInterest>(about, blank)
        .set_on::<interest_forms::PrivateActivityInterest>(about, blank)
        .set_on::<interest_forms::MarketDiscount>(about, blank)
        .set_on::<interest_forms::BondPremium>(about, blank)
        .set_on::<interest_forms::TreasuryBondPremium>(about, blank)
        .set_on::<interest_forms::TaxExemptBondPremium>(about, blank)
        .set_on::<interest_forms::StateWithheld>(about, blank)
}

/// Adds a 1099-DIV with every box blank.
pub fn with_dividends(scenario: Scenario, name: &str) -> Scenario {
    let about = &format!("dividend_forms/{name}");
    let blank = Money::ZERO;
    scenario
        .add(about)
        .set_on::<dividend_forms::Owner>(about, id("p1"))
        .set_on::<dividend_forms::Ordinary>(about, blank)
        .set_on::<dividend_forms::Qualified>(about, blank)
        .set_on::<dividend_forms::CapitalGain>(about, blank)
        .set_on::<dividend_forms::Section1250Gain>(about, blank)
        .set_on::<dividend_forms::Section1202Gain>(about, blank)
        .set_on::<dividend_forms::CollectiblesGain>(about, blank)
        .set_on::<dividend_forms::Nondividend>(about, blank)
        .set_on::<dividend_forms::FederalWithheld>(about, blank)
        .set_on::<dividend_forms::Section199a>(about, blank)
        .set_on::<dividend_forms::InvestmentExpenses>(about, blank)
        .set_on::<dividend_forms::ForeignTax>(about, blank)
        .set_on::<dividend_forms::CashLiquidation>(about, blank)
        .set_on::<dividend_forms::NoncashLiquidation>(about, blank)
        .set_on::<dividend_forms::ExemptInterest>(about, blank)
        .set_on::<dividend_forms::PrivateActivity>(about, blank)
        .set_on::<dividend_forms::StateWithheld>(about, blank)
}

/// Adds a 1099-R of a pension with code 7 that is all taxable, and every other box blank.
pub fn with_retirement(scenario: Scenario, name: &str, gross: Money) -> Scenario {
    let about = &format!("retirement_forms/{name}");
    let blank = Money::ZERO;
    scenario
        .add(about)
        .set_on::<retirement_forms::Owner>(about, id("p1"))
        .set_on::<retirement_forms::Gross>(about, gross)
        .set_on::<retirement_forms::Taxable>(about, gross)
        .set_on::<retirement_forms::TaxableNotDetermined>(about, false)
        .set_on::<retirement_forms::CapitalGain>(about, blank)
        .set_on::<retirement_forms::FederalWithheld>(about, blank)
        .set_on::<retirement_forms::UnrealizedAppreciation>(about, blank)
        .set_on::<retirement_forms::Code>(about, RetirementCode::Normal7)
        .set_on::<retirement_forms::Ira>(about, false)
        .set_on::<retirement_forms::Other>(about, blank)
        .set_on::<retirement_forms::RothRollover>(about, blank)
        .set_on::<retirement_forms::LocalWithheld>(about, blank)
        .set_on::<retirement_forms::MovedOrGiven>(about, false)
        .set_on::<retirement_forms::Source>(about, RetirementSource::IraOrRegularPayments)
        .set_on::<retirement_forms::states::Complete>(about, true)
}

/// Adds an SSA-1099 with nothing withheld.
pub fn with_benefits(scenario: Scenario, name: &str, benefits: Money) -> Scenario {
    let about = &format!("benefit_forms/{name}");
    scenario
        .add(about)
        .set_on::<benefit_forms::Owner>(about, id("p1"))
        .set_on::<benefit_forms::Benefits>(about, benefits)
        .set_on::<benefit_forms::FederalWithheld>(about, Money::ZERO)
}

/// Adds a 1099-G for unemployment paid by New York, with nothing withheld.
pub fn with_unemployment(scenario: Scenario, name: &str, compensation: Money) -> Scenario {
    let about = &format!("unemployment_forms/{name}");
    scenario
        .add(about)
        .set_on::<unemployment_forms::Owner>(about, id("p1"))
        .set_on::<unemployment_forms::Compensation>(about, compensation)
        .set_on::<unemployment_forms::FederalWithheld>(about, Money::ZERO)
        .set_on::<unemployment_forms::State>(about, facts::State::NY)
        .set_on::<unemployment_forms::StateWithheld>(about, Money::ZERO)
        .set_on::<unemployment_forms::Adjusted>(about, false)
        .set_on::<unemployment_forms::Special>(about, false)
}

/// Adds a 1098-E.
pub fn with_student_loan(scenario: Scenario, name: &str, interest: Money) -> Scenario {
    let about = &format!("student_loans/{name}");
    scenario
        .add(about)
        .set_on::<student_loans::Owner>(about, id("p1"))
        .set_on::<student_loans::Interest>(about, interest)
        .set_on::<student_loans::Limited>(about, false)
        .set_on::<student_loans::PaidByOthers>(about, false)
}

/// Adds a 1098 for a mortgage of $300,000 from 2020, and every other box blank.
pub fn with_mortgage(scenario: Scenario, name: &str, interest: Money) -> Scenario {
    let about = &format!("mortgages/{name}");
    scenario
        .add(about)
        .set_on::<mortgages::Owner>(about, id("p1"))
        .set_on::<mortgages::Interest>(about, interest)
        .set_on::<mortgages::Principal>(about, Money::dollars(300_000))
        .set_on::<mortgages::Started>(about, Date::new(2020, 5, 1).unwrap())
        .set_on::<mortgages::Refund>(about, Money::ZERO)
        .set_on::<mortgages::Points>(about, Money::ZERO)
        .set_on::<mortgages::Limited>(about, false)
}

/// Adds something to deduct.
pub fn with_deduction(
    scenario: Scenario,
    name: &str,
    kind: DeductionKind,
    amount: Money,
) -> Scenario {
    let about = &format!("deductions/{name}");
    scenario
        .add(about)
        .set_on::<deductions::Owner>(about, id("p1"))
        .set_on::<deductions::Kind>(about, kind)
        .set_on::<deductions::Amount>(about, amount)
}

/// One job and one bank account: wages of $60,000 with $7,000 withheld, and $120 of interest.
pub fn worker(year: u16) -> Scenario {
    let scenario = with_w2(
        filer(year),
        "w1",
        Money::dollars(60_000),
        Money::dollars(7_000),
    );
    with_interest(scenario, "i1", Money::dollars(120), Money::ZERO)
}

fn dollars<F: Fact<Value = Money>>(scenario: &Scenario) -> Money {
    scenario.eval::<F>().unwrap()
}

fn gap(name: &str) -> String {
    format!("unsupported us.{name} of return/r1")
}

#[test]
fn a_whole_return() {
    // Standard deductions are from page 2 of each year's form, and taxes from its tax table:
    // 60,120 - 13,850 = 46,270; 60,120 - 14,600 = 45,520; 60,120 - 15,750 = 44,370.
    for (year, taxable, tax) in [
        (2023, 46_270, 5_488),
        (2024, 45_520, 5_231),
        (2025, 44_370, 5_087),
    ] {
        let worker = worker(year);
        assert_eq!(dollars::<Agi>(&worker), Money::dollars(60_120));
        assert_eq!(dollars::<TaxableIncome>(&worker), Money::dollars(taxable));
        assert_eq!(dollars::<TotalTax>(&worker), Money::dollars(tax));
        assert_eq!(dollars::<TotalPayments>(&worker), Money::dollars(7_000));
        assert_eq!(dollars::<Refund>(&worker), Money::dollars(7_000 - tax));
        assert_eq!(dollars::<AmountOwed>(&worker), Money::ZERO);
    }
}

#[test]
fn owing_tax_instead() {
    let scenario = filer(2025)
        .set::<TotalTax>(Money::dollars(500))
        .set::<TotalPayments>(Money::dollars(499));
    assert_eq!(dollars::<AmountOwed>(&scenario), Money::dollars(1));
    assert_eq!(dollars::<Refund>(&scenario), Money::ZERO);
}

#[test]
fn cents_are_added_before_rounding() {
    let forms = with_w2(
        filer(2025),
        "w1",
        Money::cents(2_000_030),
        Money::cents(10_030),
    );
    let forms = with_w2(forms, "w2", Money::cents(1_000_030), Money::cents(5_030));
    // 20,000.30 + 10,000.30 = 30,000.60, not 20,000 + 10,000.
    assert_eq!(dollars::<Wages>(&forms), Money::dollars(30_001));
    assert_eq!(dollars::<WithheldFromWages>(&forms), Money::dollars(151));

    let forms = with_interest(filer(2025), "i1", Money::cents(1_025), Money::cents(1_024));
    let forms = with_interest(forms, "i2", Money::cents(1), Money::ZERO)
        .set_on::<interest_forms::FederalWithheld>("interest_forms/i1", Money::cents(149))
        .set_on::<interest_forms::FederalWithheld>("interest_forms/i2", Money::cents(1));
    assert_eq!(dollars::<TaxableInterest>(&forms), Money::dollars(21));
    assert_eq!(dollars::<WithheldOn1099s>(&forms), Money::dollars(2));
    let payments = forms.set::<Agi>(Money::dollars(50_000));
    assert_eq!(dollars::<TotalPayments>(&payments), Money::dollars(2));
}

#[test]
fn deductions_never_make_income_negative() {
    for year in YEARS {
        let deduction = dollars::<StandardDeduction>(&filer(year));
        for (more, taxable) in [(-1, 0), (0, 0), (1, 1)] {
            let scenario = filer(year).set::<Agi>(deduction + Money::dollars(more));
            assert_eq!(dollars::<TaxableIncome>(&scenario), Money::dollars(taxable));
        }
    }
    // Only 2025 has temporary deductions.
    let scenario = filer(2025)
        .set::<Agi>(Money::dollars(20_000))
        .set::<TemporaryDeductions>(Money::dollars(250));
    assert_eq!(dollars::<TaxableIncome>(&scenario), Money::dollars(4_000));
}

#[test]
fn credits_and_other_taxes() {
    let scenario = |credits| {
        worker(2025)
            .set::<IncomeTax>(Money::dollars(100))
            .set::<NonrefundableCredits>(Money::dollars(credits))
            .set::<OtherTaxes>(Money::dollars(7))
    };
    assert_eq!(dollars::<TotalTax>(&scenario(40)), Money::dollars(67));
    // They can't take income tax below zero, or touch the other taxes.
    assert_eq!(dollars::<TotalTax>(&scenario(101)), Money::dollars(7));
    let adjusted = worker(2025)
        .set::<OtherIncome>(Money::dollars(30))
        .set::<Adjustments>(Money::dollars(5));
    assert_eq!(dollars::<TotalIncome>(&adjusted), Money::dollars(60_150));
    assert_eq!(dollars::<Agi>(&adjusted), Money::dollars(60_145));
    let paid = worker(2025)
        .set::<EstimatedPayments>(Money::dollars(3))
        .set::<ExtensionPayment>(Money::dollars(20))
        .set::<RefundableCredits>(Money::dollars(4));
    assert_eq!(dollars::<TotalPayments>(&paid), Money::dollars(7_027));
}

#[test]
fn payments_made_directly() {
    for year in YEARS {
        // Nobody is asked for an amount unless they paid something.
        let paid = |estimated, extension| {
            worker(year)
                .set::<facts::MadeOtherPayments>(true)
                .set::<facts::EstimatedPayments>(Money::cents(estimated))
                .set::<facts::PaidUnderAnotherName>(false)
                .set::<facts::ExtensionPayment>(Money::cents(extension))
        };
        assert_eq!(dollars::<EstimatedPayments>(&worker(year)), Money::ZERO);
        assert_eq!(dollars::<ExtensionPayment>(&worker(year)), Money::ZERO);
        assert_eq!(worker(year).eval::<needs::Schedule3>(), Ok(false));
        let both = paid(100_049, 30_050);
        assert_eq!(dollars::<EstimatedPayments>(&both), Money::dollars(1_000));
        assert_eq!(dollars::<ExtensionPayment>(&both), Money::dollars(301));
        assert_eq!(dollars::<TotalPayments>(&both), Money::dollars(8_301));
        assert_eq!(both.eval::<needs::Schedule3>(), Ok(true));
        assert_eq!(paid(100_000, 0).eval::<needs::Schedule3>(), Ok(false));
        // It only matters whose they are if there are some.
        let another = |estimated| {
            paid(estimated, 0)
                .set::<facts::PaidUnderAnotherName>(true)
                .blocked::<Refund>()
        };
        assert_eq!(another(1), [gap("unhandled.payments_under_another_name")]);
        assert!(another(0).is_empty());
        let asked = worker(year)
            .set::<facts::MadeOtherPayments>(true)
            .blocked::<Refund>();
        assert_eq!(
            asked,
            [
                "facts.estimated_payments of return/r1",
                "facts.extension_payment of return/r1"
            ]
        );
    }
}

/// Checks that a change to an ordinary return stops the refund, for one reason only.
fn stops(change: impl Fn(Scenario) -> Scenario, name: &str) {
    for year in YEARS {
        let blocked = change(worker(year)).blocked::<Refund>();
        assert_eq!(blocked, [gap(name)], "{year}");
    }
}

#[test]
fn an_account_abroad_only_needs_schedule_b() {
    for year in [2023, 2024, 2025] {
        let none = with_w2(filer(year), "w1", Money::dollars(40_000), Money::ZERO);
        assert_eq!(none.eval::<crate::us::needs::ScheduleB>(), Ok(false));
        let some = none.clone().set::<facts::HadForeignAccount>(true);
        assert_eq!(
            some.blocked::<Refund>(),
            ["facts.must_report_foreign_accounts of return/r1"]
        );
        let small = some.set::<facts::MustReportForeignAccounts>(false);
        assert_eq!(small.eval::<Refund>(), none.eval::<Refund>());
        assert_eq!(small.eval::<crate::us::needs::ScheduleB>(), Ok(true));
        // It has to be answered, even though it changes no amount.
        let missing = Scenario::new(year).blocked::<crate::us::TotalTax>();
        assert!(missing.contains(&"facts.had_foreign_account of return/r1".to_owned()));
        // Form 8938 can be needed without an account. It doesn't change the income.
        let large = none.clone().set::<facts::HasLargeForeignAssets>(true);
        assert_eq!(
            large.eval::<crate::us::Agi>(),
            none.eval::<crate::us::Agi>()
        );
        assert_eq!(
            large.blocked::<Refund>(),
            ["unsupported us.unhandled.large_foreign_assets of return/r1"]
        );
    }
}

#[test]
fn answers_that_stop_the_return() {
    stops(|s| s.set::<facts::HasOtherIncome>(true), "other_income");
    stops(
        |s| s.set::<facts::HadDigitalAssets>(true),
        "unhandled.digital_assets",
    );
    stops(|s| s.set::<facts::HasAdjustments>(true), "adjustments");
    stops(|s| s.set::<facts::OwesOtherTaxes>(true), "other_taxes");
    stops(
        |s| s.set::<facts::HasForeignTrust>(true),
        "unhandled.foreign_trust",
    );
    stops(
        |s| s.set::<facts::HasForeignFundOrCompany>(true),
        "unhandled.foreign_fund_or_company",
    );
    stops(
        |s| s.set::<facts::HadMarketplaceInsurance>(true),
        "unhandled.marketplace_insurance",
    );
    stops(
        |s| s.set::<person::HadChurchPay>(true),
        "unhandled.self_employment_tax",
    );
    stops(
        |s| s.set::<facts::KeptIncentiveStock>(true),
        "unhandled.incentive_stock",
    );
    stops(
        |s| s.set::<facts::TransferredVehicleCredit>(true),
        "unhandled.vehicle_credit_repayment",
    );
    stops(
        |s| s.set::<facts::SomeoneDied>(true),
        "unhandled.someone_died",
    );
    stops(
        |s| s.set::<person::NonresidentAlien>(true),
        "unhandled.nonresident",
    );

    let credits = worker(2025).set::<facts::HasOtherCredits>(true);
    assert_eq!(
        credits.blocked::<Refund>(),
        [gap("nonrefundable_credits"), gap("refundable_credits")]
    );
}

#[test]
fn pay_from_a_foreign_government() {
    stops(
        |s| s.set::<person::HadForeignGovernmentPay>(true),
        "unhandled.self_employment_tax",
    );
}

#[test]
fn only_single_filers_and_couples() {
    use FilingStatus::{HeadOfHousehold, MarriedJoint, MarriedSeparate, Single, SurvivingSpouse};
    // One person can't be a couple, or two people one single person.
    for status in [
        MarriedJoint,
        MarriedSeparate,
        HeadOfHousehold,
        SurvivingSpouse,
    ] {
        stops(|s| s.set::<FilingStatus>(status), "unhandled.other_status");
    }
    for (status, other) in [
        (Single, true),
        (MarriedJoint, false),
        (MarriedSeparate, true),
    ] {
        let two = married(filer(2025)).set::<FilingStatus>(status);
        assert_eq!(two.eval::<found::OtherStatus>(), Ok(other), "{status:?}");
    }
    let three = married(filer(2025)).add("person/p3");
    assert_eq!(three.eval::<found::OtherStatus>(), Ok(true));
}

#[test]
fn a_couple() {
    // Each year's joint standard deduction and tax table: 120,120 - 27,700 = 92,420;
    // 120,120 - 29,200 = 90,920; 120,120 - 31,500 = 88,620. The tables print 10,653, 10,448 and
    // 10,161 for the rows that hold them.
    for (year, taxable, tax) in [
        (2023, 92_420, joint_tax(92_425, 22_000, 89_450)),
        (2024, 90_920, joint_tax(90_925, 23_200, 94_300)),
        (2025, 88_620, joint_tax(88_625, 23_850, 96_950)),
    ] {
        let couple = with_w2(
            married(worker(year)),
            "w2",
            Money::dollars(60_000),
            Money::dollars(5_000),
        )
        .set_on::<w2s::Owner>("w2s/w2", id("p2"));
        assert_eq!(dollars::<TaxableIncome>(&couple), Money::dollars(taxable));
        assert_eq!(dollars::<TotalTax>(&couple), tax, "{year}");
        assert_eq!(dollars::<Refund>(&couple), Money::dollars(12_000) - tax);
    }
}

/// 10% up to one amount, 12% up to the next and 22% after it, as the joint schedules print.
fn joint_tax(middle: i64, ten: i64, twelve: i64) -> Money {
    let slice = |from: i64, to: i64| (middle.min(to) - from).max(0);
    let cents = slice(0, ten) * 10 + slice(ten, twelve) * 12 + slice(twelve, i64::MAX) * 22;
    Money::cents(cents).round(RoundTo::Dollar, Rounding::HalfUp)
}

// Every row for these two statuses in the Standard Deduction Charts.
#[test]
fn deductions_for_age_and_blindness() {
    for (year, single, joint) in [
        (
            2023,
            [13_850, 15_700, 17_550],
            [27_700, 29_200, 30_700, 32_200, 33_700],
        ),
        (
            2024,
            [14_600, 16_550, 18_500],
            [29_200, 30_750, 32_300, 33_850, 35_400],
        ),
        (
            2025,
            [15_750, 17_750, 19_750],
            [31_500, 33_100, 34_700, 36_300, 37_900],
        ),
    ] {
        let old = Date::new(year - 70, 3, 3).unwrap();
        let blind = |s: Scenario, about: &str| s.set_on::<person::Blind>(about, true);
        let older = |s: Scenario, about: &str| s.set_on::<person::BirthDate>(about, old);
        let (p1, p2) = ("person/p1", "person/p2");
        let check = |s: Scenario, amount: i64| {
            assert_eq!(
                dollars::<StandardDeduction>(&s),
                Money::dollars(amount),
                "{year}"
            );
        };
        check(filer(year), single[0]);
        check(blind(filer(year), p1), single[1]);
        check(older(filer(year), p1), single[1]);
        check(older(blind(filer(year), p1), p1), single[2]);
        let couple = || married(filer(year));
        check(couple(), joint[0]);
        check(older(couple(), p2), joint[1]);
        check(older(blind(couple(), p1), p2), joint[2]);
        check(older(older(blind(couple(), p1), p1), p2), joint[3]);
        check(
            blind(older(older(blind(couple(), p1), p1), p2), p2),
            joint[4],
        );
    }
}

// Schedule 1-A, Part V.
#[test]
fn the_deduction_for_seniors() {
    let old = Date::new(1950, 3, 3).unwrap();
    let senior = |s: Scenario, about: &str| s.set_on::<person::BirthDate>(about, old);
    let single = |agi| senior(filer(2025), "person/p1").set::<Agi>(Money::cents(agi));
    for (agi, deduction) in [
        (7_499_900, 6_000),
        (7_500_000, 6_000),
        // 6% of $1 is 6 cents, which rounds to nothing.
        (7_500_100, 6_000),
        (8_500_000, 5_400),
        (17_499_900, 0),
        (17_500_000, 0),
        (17_500_100, 0),
        (20_000_000, 0),
    ] {
        let found = dollars::<SeniorDeduction>(&single(agi));
        assert_eq!(found, Money::dollars(deduction), "{agi}");
    }
    let couple = || married(filer(2025)).set::<Agi>(Money::dollars(160_000));
    let one = senior(couple(), "person/p2");
    assert_eq!(dollars::<SeniorDeduction>(&one), Money::dollars(5_400));
    let both = senior(senior(couple(), "person/p1"), "person/p2");
    assert_eq!(dollars::<SeniorDeduction>(&both), Money::dollars(10_800));
    // 160,000 - (31,500 + 2 x 1,600) - 10,800.
    assert_eq!(dollars::<TaxableIncome>(&both), Money::dollars(114_500));
    let no_number = both.set_on::<person::SsnValidForWork>("person/p1", false);
    assert_eq!(
        dollars::<SeniorDeduction>(&no_number),
        Money::dollars(5_400)
    );
    assert_eq!(dollars::<SeniorDeduction>(&couple()), Money::ZERO);
}

// Nobody younger has to say what kind of Social Security number they have.
#[test]
fn only_seniors_are_asked_about_their_number() {
    type Gets = super::person::GetsSeniorDeduction;
    let born = |year| {
        Scenario::new(2025)
            .set::<person::BirthDate>(Date::new(year, 3, 3).unwrap())
            .blocked::<Gets>()
    };
    assert!(born(1990).is_empty());
    assert_eq!(born(1950), ["facts.person.ssn_valid_for_work of person/p1"]);
    // Nor before we know how old they are.
    assert_eq!(
        Scenario::new(2025).blocked::<Gets>(),
        ["facts.person.birth_date of person/p1"]
    );
}

#[test]
fn birthdays() {
    let on = |year, born| filer(year).set::<person::BirthDate>(born);
    let date = |year, month, day| Date::new(year, month, day).unwrap();
    for year in YEARS {
        // Someone born on January 1 is a year older the day before.
        for (born, older) in [
            (date(year - 64, 1, 1), true),
            (date(year - 64, 1, 2), false),
            (date(year - 65, 12, 31), true),
        ] {
            assert_eq!(
                on(year, born).eval::<super::person::Is65>(),
                Ok(older),
                "{born}"
            );
        }
        // 25 is the age for the earned income credit.
        for (born, possible) in [
            (date(year - 24, 1, 1), true),
            (date(year - 24, 1, 2), false),
        ] {
            let scenario = on(year, born)
                .set::<Agi>(Money::dollars(10_000))
                .set::<Wages>(Money::dollars(10_000));
            let found = scenario.eval::<found::LowEarnedIncome>();
            assert_eq!(found, Ok(possible), "{born}");
        }
        // The credit counts someone as 65 a day later than the standard deduction does.
        for (born, possible) in [
            (date(year - 64, 1, 1), true),
            (date(year - 65, 12, 31), false),
        ] {
            let scenario = on(year, born)
                .set::<Agi>(Money::dollars(10_000))
                .set::<Wages>(Money::dollars(10_000));
            let found = scenario.eval::<found::LowEarnedIncome>();
            assert_eq!(found, Ok(possible), "{born}");
        }
        // Under 24, investment income can be taxed at a parent's rate.
        for (born, child) in [
            (date(year - 23, 1, 1), false),
            (date(year - 23, 1, 2), true),
        ] {
            let scenario = on(year, born).set::<TaxableInterest>(Money::dollars(10_000));
            let found = scenario.eval::<found::ChildWithInvestmentIncome>();
            assert_eq!(found, Ok(child), "{born}");
        }
    }
}

/// Checks a test that starts just over a limit. Each limit is copied from the source named in
/// `params/us`.
fn starts_over<Found: Fact<Value = bool>>(limit: Money, scenario: impl Fn(Money) -> Scenario) {
    let cent = Money::cents(1);
    for (amount, found) in [(limit - cent, false), (limit, false), (limit + cent, true)] {
        assert_eq!(scenario(amount).eval::<Found>(), Ok(found), "{amount}");
    }
}

#[test]
fn limits() {
    let young = Date::new(2004, 5, 5).unwrap();
    for (year, interest, credit, social_security, deferrals, simple) in [
        (2023, 2_500, 17_640, 993_240, 22_500, 15_500),
        (2024, 2_600, 18_591, 1_045_320, 23_000, 16_000),
        (2025, 2_700, 19_104, 1_091_820, 23_500, 16_500),
    ] {
        starts_over::<found::ChildWithInvestmentIncome>(Money::dollars(interest), |amount| {
            filer(year)
                .set::<person::BirthDate>(young)
                .set::<TaxableInterest>(amount)
        });
        starts_over::<found::ChildWithInvestmentIncome>(Money::dollars(interest), |amount| {
            filer(year)
                .set::<person::BirthDate>(young)
                .set::<Unemployment>(amount)
        });
        starts_over::<found::ExcessSocialSecurity>(Money::cents(social_security), |amount| {
            worker(year).set_on::<w2s::SocialSecurityWithheld>("w2s/w1", amount)
        });
        for (code, limit) in [
            (W2Code::D, deferrals),
            (W2Code::E, deferrals),
            (W2Code::F, deferrals),
            (W2Code::G, deferrals),
            (W2Code::S, simple),
            (W2Code::AA, deferrals),
            (W2Code::BB, deferrals),
            (W2Code::EE, deferrals),
        ] {
            starts_over::<found::ExcessDeferrals>(Money::dollars(limit), |amount| {
                with_code(worker(year), "c1", code, amount)
            });
        }
        // The credit needs AGI under the limit, not at it.
        for (agi, possible) in [(credit - 1, true), (credit, false), (credit + 1, false)] {
            let scenario = worker(year).set::<Agi>(Money::dollars(agi));
            assert_eq!(scenario.eval::<found::LowEarnedIncome>(), Ok(possible));
        }
    }
    for (year, limit) in [(2023, 24_210), (2024, 25_511), (2025, 26_214)] {
        for (agi, possible) in [(limit - 1, true), (limit, false), (limit + 1, false)] {
            let couple = married(worker(year)).set::<Agi>(Money::dollars(agi));
            assert_eq!(couple.eval::<found::LowEarnedIncome>(), Ok(possible));
        }
    }
}

pub fn with_code(scenario: Scenario, row: &str, code: W2Code, amount: Money) -> Scenario {
    let about = &format!("w2s.coded/w1/{row}");
    scenario
        .add(about)
        .set_on::<coded::Code>(about, code)
        .set_on::<coded::Amount>(about, amount)
}

#[test]
fn deferrals_are_added_together() {
    let half = Money::dollars(12_000);
    let roth = with_code(worker(2025), "c1", W2Code::D, half);
    let roth = with_code(roth, "c2", W2Code::AA, half);
    assert_eq!(
        roth.blocked::<Refund>(),
        [gap("unhandled.excess_deferrals")]
    );
    // Section 457 plans count too, because the sources disagree about their limit.
    for (first, second) in [(W2Code::D, W2Code::G), (W2Code::G, W2Code::EE)] {
        let both = with_code(worker(2025), "c1", first, half);
        let both = with_code(both, "c2", second, half);
        assert_eq!(
            both.blocked::<Refund>(),
            [gap("unhandled.excess_deferrals")]
        );
    }
}

// Two people who are each under a limit aren't over it together.
#[test]
fn limits_for_each_person() {
    let couple = |owner: &str| {
        let couple = with_w2(married(worker(2025)), "w2", Money::ZERO, Money::ZERO)
            .set_on::<w2s::Owner>("w2s/w2", id(owner))
            .set_on::<w2s::SocialSecurityWithheld>("w2s/w1", Money::dollars(6_000))
            .set_on::<w2s::SocialSecurityWithheld>("w2s/w2", Money::dollars(6_000));
        let couple = with_code(couple, "c1", W2Code::D, Money::dollars(20_000));
        let about = "w2s.coded/w2/c1";
        couple
            .add(about)
            .set_on::<coded::Code>(about, W2Code::D)
            .set_on::<coded::Amount>(about, Money::dollars(20_000))
    };
    for (owner, over) in [("p2", false), ("p1", true)] {
        let couple = couple(owner);
        assert_eq!(couple.eval::<found::ExcessSocialSecurity>(), Ok(over));
        assert_eq!(couple.eval::<found::ExcessDeferrals>(), Ok(over));
    }
}

/// Someone with a job at each of these, and this much Social Security tax withheld in cents.
fn jobs(year: u16, jobs: &[(&str, i64)]) -> Scenario {
    let mut scenario = worker(year);
    for (number, (employer, withheld)) in jobs.iter().enumerate() {
        let name = format!("w{}", number + 1);
        let about = &format!("w2s/{name}");
        if number > 0 {
            scenario = with_w2(scenario, &name, Money::ZERO, Money::ZERO);
        }
        scenario = scenario
            .set_on::<w2s::EmployerEin>(about, (*employer).to_owned())
            .set_on::<w2s::SocialSecurityWithheld>(about, Money::cents(*withheld));
    }
    scenario
}

// The limits are in the instructions for Schedule 3, line 11.
#[test]
fn too_much_social_security_tax_comes_back() {
    let (one, two) = ("00-0000001", "00-0000002");
    for (year, limit) in [(2023, 993_240), (2024, 1_045_320), (2025, 1_091_820)] {
        let with = |over: i64| jobs(year, &[(one, limit - 100_000), (two, 100_000 + over)]);
        for (over, credit) in [(-100, 0), (0, 0), (49, 0), (50, 1), (100, 1), (12_345, 123)] {
            let scenario = with(over);
            let credit = Money::dollars(credit);
            assert_eq!(dollars::<ExcessSocialSecurityCredit>(&scenario), credit);
            assert_eq!(dollars::<OtherPayments>(&scenario), credit);
            assert_eq!(
                dollars::<TotalPayments>(&scenario) - dollars::<TotalPayments>(&with(0)),
                credit
            );
            assert_eq!(
                scenario.eval::<needs::Schedule3>(),
                Ok(credit != Money::ZERO)
            );
        }
    }
}

// Two times 100.50 is 201, but each rounded first would come to 202.
#[test]
fn two_people_share_one_line_for_social_security_tax() {
    let mut scenario = married(jobs(2025, &[("1", 600_000), ("2", 501_870)]));
    for (name, employer, withheld) in [("w3", "3", 600_000), ("w4", "4", 501_870)] {
        let about = &format!("w2s/{name}");
        scenario = with_w2(scenario, name, Money::ZERO, Money::ZERO)
            .set_on::<w2s::Owner>(about, id("p2"))
            .set_on::<w2s::EmployerEin>(about, employer.to_owned())
            .set_on::<w2s::SocialSecurityWithheld>(about, Money::cents(withheld));
    }
    assert_eq!(
        dollars::<ExcessSocialSecurityCredit>(&scenario),
        Money::dollars(201)
    );
}

#[test]
fn one_employer_that_withheld_too_much_stops_the_return() {
    let stop = [gap("unhandled.excess_social_security")];
    let limit = 1_091_820;
    let (one, two) = ("00-0000001", "00-0000002");
    for (withheld, stops) in [(limit - 100, false), (limit, false), (limit + 1, true)] {
        let scenario = jobs(2025, &[(one, withheld), (two, 500)]);
        assert_eq!(scenario.blocked::<Refund>() == stop, stops, "{withheld}");
    }
    // Two W-2s from the same employer are one, however its number was typed.
    for same in [one, "000000001"] {
        let scenario = jobs(2025, &[(one, 600_000), (same, 600_000)]);
        assert_eq!(scenario.blocked::<Refund>(), stop);
    }
    // The number is only asked for if it matters.
    let unnamed = |withheld| {
        with_w2(worker(2025), "w2", Money::ZERO, Money::ZERO)
            .set_on::<w2s::SocialSecurityWithheld>("w2s/w2", Money::cents(withheld))
    };
    assert_eq!(unnamed(limit).blocked::<Refund>(), Vec::<String>::new());
    assert_eq!(
        unnamed(limit + 1).blocked::<Refund>(),
        [
            "facts.w2s.employer_ein of w2s/w1",
            "facts.w2s.employer_ein of w2s/w2"
        ]
    );
}

#[test]
fn a_married_child_filing_jointly() {
    let young = Date::new(2004, 5, 5).unwrap();
    let scenario = married(filer(2025))
        .set::<person::BirthDate>(young)
        .set::<TaxableInterest>(Money::dollars(10_000));
    assert_eq!(
        scenario.eval::<found::ChildWithInvestmentIncome>(),
        Ok(false)
    );
}

#[test]
fn w2_boxes_that_stop_the_return() {
    let name = "unhandled.special_w2_box";
    let dollar = Money::dollars(1);
    stops(|s| s.set_on::<w2s::AllocatedTips>("w2s/w1", dollar), name);
    // They have nobody that it could be for.
    stops(
        |s| s.set_on::<w2s::DependentCareBenefits>("w2s/w1", dollar),
        "unhandled.unusual_care_benefits",
    );
    stops(
        |s| s.set_on::<w2s::NonqualifiedPlans>("w2s/w1", dollar),
        name,
    );
    stops(|s| s.set_on::<w2s::StatutoryEmployee>("w2s/w1", true), name);

    let name = "unhandled.special_w2_code";
    use W2Code::{A, B, C, D, DD, FF, GG, H, HH, II, J, K, L, M, N, P, Q, R, T, V, W, Y, Z};
    for code in [A, B, FF, H, K, M, N, Q, R, T, Z] {
        stops(|s| with_code(s, "c1", code, dollar), name);
    }
    // It is fine once they say that they have a health savings account.
    stops(
        |s| with_code(s, "c1", W, dollar),
        "unhandled.unmentioned_hsa",
    );
    let waiver = with_code(worker(2025), "c1", II, dollar);
    assert_eq!(waiver.blocked::<Refund>(), [gap(name)]);
    for code in [C, D, DD, GG, HH, J, L, P, V, Y] {
        let scenario = with_code(worker(2025), "c1", code, dollar);
        assert!(scenario.blocked::<Refund>().is_empty(), "{code:?}");
    }
}

#[test]
fn box_14() {
    let with = |scenario: Scenario, kind| {
        let about = "w2s.other/w1/o1";
        scenario
            .add(about)
            .set_on::<other::Kind>(about, kind)
            .set_on::<other::Amount>(about, Money::dollars(1))
    };
    let name = "unhandled.unexplained_w2_amount";
    stops(|s| with(s, Box14Kind::SomethingElse), name);
    let explained = with(worker(2025), Box14Kind::FamilyLeaveInsurance);
    assert!(explained.blocked::<Refund>().is_empty());
}

#[test]
fn interest_that_stops_the_return() {
    fn check<F: Fact<Value = Money>>() {
        stops(
            |s| s.set_on::<F>("interest_forms/i1", Money::dollars(1)),
            "unhandled.special_interest",
        );
    }
    check::<interest_forms::InvestmentExpenses>();
    check::<interest_forms::ForeignTax>();
    check::<interest_forms::TaxExemptInterest>();
    check::<interest_forms::PrivateActivityInterest>();
    check::<interest_forms::MarketDiscount>();
    check::<interest_forms::BondPremium>();
    check::<interest_forms::TreasuryBondPremium>();
    check::<interest_forms::TaxExemptBondPremium>();
}

/// `worker` with $1,000 of dividends, of which $800 are qualified, and a $300 gain from the fund.
fn investor(year: u16) -> Scenario {
    let about = "dividend_forms/d1";
    with_dividends(worker(year), "d1")
        .set::<facts::HasBrieflyHeldDividends>(false)
        .set_on::<dividend_forms::Ordinary>(about, Money::dollars(1_000))
        .set_on::<dividend_forms::Qualified>(about, Money::dollars(800))
        .set_on::<dividend_forms::CapitalGain>(about, Money::dollars(300))
}

#[test]
fn dividends_are_income() {
    let scenario = investor(2025)
        .set_on::<dividend_forms::FederalWithheld>("dividend_forms/d1", Money::cents(2_450));
    assert_eq!(
        dollars::<OrdinaryDividends>(&scenario),
        Money::dollars(1_000)
    );
    assert_eq!(
        dollars::<QualifiedDividends>(&scenario),
        Money::dollars(800)
    );
    assert_eq!(dollars::<LowerRateIncome>(&scenario), Money::dollars(1_100));
    // 60,000 + 120 + 1,000 + 300. The qualified part isn't added again.
    assert_eq!(dollars::<Agi>(&scenario), Money::dollars(61_420));
    assert_eq!(
        dollars::<NetInvestmentIncome>(&scenario),
        Money::dollars(1_420)
    );
    assert_eq!(dollars::<WithheldOn1099s>(&scenario), Money::dollars(25));
}

#[test]
fn dividends_that_stop_the_return() {
    fn check<F: Fact<Value = Money>>() {
        let scenario = investor(2025).set_on::<F>("dividend_forms/d1", Money::cents(1));
        assert_eq!(
            scenario.blocked::<Refund>(),
            [gap("unhandled.special_dividends")]
        );
    }
    check::<dividend_forms::Section1250Gain>();
    check::<dividend_forms::Section1202Gain>();
    check::<dividend_forms::CollectiblesGain>();
    check::<dividend_forms::Nondividend>();
    check::<dividend_forms::InvestmentExpenses>();
    check::<dividend_forms::CashLiquidation>();
    check::<dividend_forms::NoncashLiquidation>();
    check::<dividend_forms::ExemptInterest>();
    check::<dividend_forms::PrivateActivity>();

    // Boxes 1b and 5 can't be more than box 1a.
    let with = |qualified, reit| {
        investor(2025)
            .set_on::<dividend_forms::Qualified>("dividend_forms/d1", Money::dollars(qualified))
            .set_on::<dividend_forms::Section199a>("dividend_forms/d1", Money::dollars(reit))
            .eval::<found::SpecialDividends>()
    };
    assert_eq!(with(1_000, 1_000), Ok(false));
    assert_eq!(with(1_001, 0), Ok(true));
    assert_eq!(with(0, 1_001), Ok(true));
}

#[test]
fn dividends_on_shares_held_briefly() {
    let about = "dividend_forms/d1";
    let ask = ["facts.has_briefly_held_dividends of return/r1"];
    let plain = with_dividends(worker(2025), "d1")
        .set_on::<dividend_forms::Ordinary>(about, Money::dollars(1_000));
    // Only for an amount in box 1b or 5.
    assert!(plain.blocked::<Refund>().is_empty());
    let one = Money::dollars(1);
    let qualified = plain
        .clone()
        .set_on::<dividend_forms::Qualified>(about, one);
    assert_eq!(qualified.blocked::<QualifiedDividends>(), ask);
    let reit = plain.set_on::<dividend_forms::Section199a>(about, one);
    assert_eq!(reit.blocked::<found::BrieflyHeldDividends>(), ask);
    let briefly = investor(2025).set::<facts::HasBrieflyHeldDividends>(true);
    assert_eq!(
        briefly.blocked::<Refund>(),
        [gap("unhandled.briefly_held_dividends")]
    );
}

#[test]
fn foreign_tax_on_dividends() {
    let paid = |scenario: Scenario, cents| {
        scenario.set_on::<dividend_forms::ForeignTax>("dividend_forms/d1", Money::cents(cents))
    };
    let fine = |scenario: Scenario| scenario.set::<facts::ForeignTaxMayNotCount>(false);
    // The question only comes up when there is some.
    assert!(investor(2025).blocked::<Refund>().is_empty());
    assert_eq!(
        paid(investor(2025), 1).blocked::<Refund>(),
        ["facts.foreign_tax_may_not_count of return/r1"]
    );
    let doubtful = paid(investor(2025), 1).set::<facts::ForeignTaxMayNotCount>(true);
    let stopped = [gap("unhandled.foreign_tax")];
    assert_eq!(doubtful.blocked::<Refund>(), stopped);
    for year in YEARS {
        for (scenario, limit) in [(investor(year), 30_000), (married(investor(year)), 60_000)] {
            for cents in [limit - 100, limit] {
                let scenario = fine(paid(scenario.clone(), cents));
                assert_eq!(dollars::<ForeignTaxCredit>(&scenario), Money::cents(cents));
            }
            let over = fine(paid(scenario, limit + 1));
            assert_eq!(over.blocked::<Refund>(), stopped);
        }
    }
    let scenario = fine(paid(investor(2025), 5_000));
    assert_eq!(
        dollars::<TotalTax>(&scenario),
        dollars::<IncomeTax>(&scenario) - Money::dollars(50)
    );
    // It can't be more than the tax.
    let little = scenario.set::<IncomeTax>(Money::dollars(20));
    assert_eq!(dollars::<ForeignTaxCredit>(&little), Money::dollars(20));
}

#[test]
fn the_deduction_for_reit_dividends() {
    let reit = |scenario: Scenario, amount| {
        scenario.set_on::<dividend_forms::Section199a>("dividend_forms/d1", Money::dollars(amount))
    };
    assert_eq!(dollars::<BusinessDeduction>(&investor(2025)), Money::ZERO);
    // An old loss only matters to someone who has some.
    assert_eq!(
        reit(investor(2025), 200).blocked::<Refund>(),
        ["facts.has_partnership_loss of return/r1"]
    );
    let lost = reit(investor(2025), 200).set::<facts::HasPartnershipLoss>(true);
    assert_eq!(
        lost.blocked::<Refund>(),
        [gap("unhandled.partnership_loss")]
    );
    let scenario = reit(investor(2025), 200).set::<facts::HasPartnershipLoss>(false);
    assert_eq!(dollars::<BusinessDeduction>(&scenario), Money::dollars(40));
    assert_eq!(
        dollars::<TaxableIncome>(&scenario),
        Money::dollars(61_420 - 15_750 - 40)
    );
    assert_eq!(
        dollars::<MinimumTaxIncome>(&scenario),
        Money::dollars(61_420 - 40)
    );
    // At most 20% of the income that isn't taxed at the lower rates.
    for (income, expected) in [(1_299, 40), (1_300, 40), (1_200, 20), (1_100, 0), (500, 0)] {
        let scenario = scenario
            .clone()
            .set::<IncomeBeforeBusinessDeduction>(Money::dollars(income));
        let found = dollars::<BusinessDeduction>(&scenario);
        assert_eq!(found, Money::dollars(expected), "{income}");
    }
}

#[test]
fn a_young_investor() {
    let young = Date::new(2004, 5, 5).unwrap();
    // 120 + 1,000 + 300 is 1,420, and the limit is 2,700.
    let scenario = investor(2025).set::<person::BirthDate>(young);
    let with = |ordinary| {
        scenario
            .clone()
            .set_on::<dividend_forms::Ordinary>("dividend_forms/d1", Money::dollars(ordinary))
            .eval::<found::ChildWithInvestmentIncome>()
    };
    assert_eq!(with(2_280), Ok(false));
    assert_eq!(with(2_281), Ok(true));
}

#[test]
fn nothing_is_assumed() {
    // An empty return asks its questions, rather than showing a refund of zero.
    let empty = Scenario::new(2025).blocked::<Refund>();
    for fact in [
        "facts.filing_status of return/r1",
        "facts.has_other_income of return/r1",
        "facts.person.birth_date of person/p1",
        "facts.w2s.complete of household",
        "facts.interest_forms.complete of household",
        "facts.dividend_forms.complete of household",
        "facts.retirement_forms.complete of household",
        "facts.mortgages.complete of household",
        "facts.deductions.complete of household",
    ] {
        assert!(empty.iter().any(|line| line == fact), "{fact}: {empty:?}");
    }
    let unlisted = worker(2025).set::<w2s::Complete>(false);
    assert_eq!(
        unlisted.blocked::<Refund>(),
        ["facts.w2s.complete of household"]
    );
}

/// The printed worksheet, for someone who earned this much.
#[test]
fn the_standard_deduction_of_someone_who_can_be_claimed() {
    for (year, least, more, full) in [
        (2023, 1_250, 400, 13_850),
        (2024, 1_300, 450, 14_600),
        (2025, 1_350, 450, 15_750),
    ] {
        let claimed = |wages| {
            with_w2(filer(year), "w1", Money::dollars(wages), Money::ZERO)
                .set::<person::CanBeClaimed>(true)
        };
        let most = full - more;
        for (wages, expected) in [
            (0, least),
            (least - more - 1, least),
            (least - more, least),
            (least - more + 1, least + 1),
            (5_000, 5_000 + more),
            (most - 1, full - 1),
            (most, full),
            (most + 1, full),
        ] {
            let deduction = claimed(wages).eval::<StandardDeduction>();
            assert_eq!(deduction, Ok(Money::dollars(expected)), "{year}: {wages}");
        }
        // Being blind adds the same as for anyone else.
        let blind = claimed(5_000).set::<person::Blind>(true);
        let sighted = claimed(5_000).eval::<StandardDeduction>().unwrap();
        let extra = filer(year)
            .set::<person::Blind>(true)
            .eval::<StandardDeduction>()
            .unwrap()
            - Money::dollars(full);
        assert!(extra > Money::ZERO);
        assert_eq!(blind.eval::<StandardDeduction>(), Ok(sighted + extra));
        // Interest isn't earned.
        let interest = with_interest(claimed(0), "i1", Money::dollars(900), Money::ZERO);
        assert_eq!(
            interest.eval::<StandardDeduction>(),
            Ok(Money::dollars(least))
        );
        assert_eq!(claimed(20_000).blocked::<Refund>(), Vec::<String>::new());
    }
}

#[test]
fn age_blindness_and_a_changed_answer_for_someone_who_can_be_claimed() {
    for year in 2023..=2025 {
        let old = |scenario: Scenario| {
            scenario
                .set::<person::BirthDate>(Date::new(year - 70, 6, 15).unwrap())
                .set::<person::Blind>(true)
        };
        let usual = worker(year);
        let extra = old(usual.clone()).eval::<StandardDeduction>().unwrap()
            - usual.eval::<StandardDeduction>().unwrap();
        let claimed = with_w2(filer(year), "w1", Money::dollars(5_000), Money::ZERO)
            .set::<person::CanBeClaimed>(true);
        assert_eq!(
            old(claimed.clone()).eval::<StandardDeduction>().unwrap(),
            claimed.eval::<StandardDeduction>().unwrap() + extra
        );
        // Left over from before they said that nobody can.
        let left = usual.set::<facts::IsClaimed>(true);
        assert_eq!(left.eval::<crate::us::IsClaimed>(), Ok(false));
    }
}

#[test]
fn a_couple_or_a_parent_who_can_be_claimed_stops() {
    let couple = married(worker(2025)).set_on::<person::CanBeClaimed>("person/p2", true);
    let stop = gap("unhandled.claimed_by_someone");
    assert_eq!(couple.blocked::<Refund>(), std::slice::from_ref(&stop));
    let parent = worker(2025)
        .set::<person::CanBeClaimed>(true)
        .set::<facts::HasDependents>(true);
    assert!(parent.blocked::<Refund>().contains(&stop));
}
