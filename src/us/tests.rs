//! Tests of the federal rules together. Every person and form here is invented.

use super::*;
use crate::engine::{EntityId, Fact};
use crate::facts::w2s::{coded, other};
use crate::facts::{self, Box14Kind, FilingStatus, W2Code, interest_forms, person, w2s};
use crate::scenario::Scenario;

const YEARS: std::ops::RangeInclusive<u16> = 2023..=2025;

fn id(text: &str) -> EntityId {
    EntityId::new(text).unwrap()
}

/// Someone born in 1990 with nothing unusual, who has listed no W-2s or interest yet.
pub fn filer(year: u16) -> Scenario {
    Scenario::new(year)
        .set::<FilingStatus>(FilingStatus::Single)
        .set::<facts::HasDependents>(false)
        .set::<facts::HasOtherIncome>(false)
        .set::<facts::HasAdjustments>(false)
        .set::<facts::Itemizes>(false)
        .set::<facts::HasTipsOvertimeOrCarLoan>(false)
        .set::<facts::HasOtherCredits>(false)
        .set::<facts::HadMarketplaceInsurance>(false)
        .set::<facts::OwesOtherTaxes>(false)
        .set::<facts::MadeOtherPayments>(false)
        .set::<facts::KeptIncentiveStock>(false)
        .set::<facts::TransferredVehicleCredit>(false)
        .set::<facts::HasForeignAccounts>(false)
        .set::<person::BirthDate>(Date::new(1990, 6, 15).unwrap())
        .set::<person::Blind>(false)
        .set::<person::CanBeClaimed>(false)
        .set::<person::NonresidentAlien>(false)
        .set::<person::HadChurchPay>(false)
        .set::<person::HadForeignGovernmentPay>(false)
        .set::<w2s::Complete>(true)
        .set::<interest_forms::Complete>(true)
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
    assert_eq!(dollars::<WithheldFromInterest>(&forms), Money::dollars(2));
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
        .set::<OtherPayments>(Money::dollars(3))
        .set::<RefundableCredits>(Money::dollars(4));
    assert_eq!(dollars::<TotalPayments>(&paid), Money::dollars(7_007));
}

/// Checks that a change to an ordinary return stops the refund, for one reason only.
fn stops(change: impl Fn(Scenario) -> Scenario, name: &str) {
    for year in YEARS {
        let blocked = change(worker(year)).blocked::<Refund>();
        assert_eq!(blocked, [gap(name)], "{year}");
    }
}

#[test]
fn answers_that_stop_the_return() {
    stops(
        |s| s.set::<facts::HasDependents>(true),
        "unhandled.dependents",
    );
    stops(|s| s.set::<facts::HasOtherIncome>(true), "other_income");
    stops(|s| s.set::<facts::HasAdjustments>(true), "adjustments");
    stops(|s| s.set::<facts::Itemizes>(true), "unhandled.itemizing");
    stops(|s| s.set::<facts::OwesOtherTaxes>(true), "other_taxes");
    stops(
        |s| s.set::<facts::MadeOtherPayments>(true),
        "other_payments",
    );
    stops(
        |s| s.set::<facts::HasForeignAccounts>(true),
        "unhandled.foreign_accounts",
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
        "unhandled.alternative_minimum_tax",
    );
    stops(
        |s| s.set::<facts::TransferredVehicleCredit>(true),
        "unhandled.vehicle_credit_repayment",
    );
    stops(|s| s.set::<person::Blind>(true), "unhandled.older_or_blind");
    stops(
        |s| s.set::<person::CanBeClaimed>(true),
        "unhandled.claimed_by_someone",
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
    // This only matters from 2025.
    let tips = |year| worker(year).set::<facts::HasTipsOvertimeOrCarLoan>(true);
    assert_eq!(
        tips(2025).blocked::<Refund>(),
        [gap("temporary_deductions")]
    );
    assert!(tips(2024).blocked::<Refund>().is_empty());
}

#[test]
fn pay_from_a_foreign_government() {
    stops(
        |s| s.set::<person::HadForeignGovernmentPay>(true),
        "unhandled.self_employment_tax",
    );
}

#[test]
fn only_single_filers() {
    use FilingStatus::{HeadOfHousehold, MarriedJoint, MarriedSeparate, SurvivingSpouse};
    for status in [
        MarriedJoint,
        MarriedSeparate,
        HeadOfHousehold,
        SurvivingSpouse,
    ] {
        stops(|s| s.set::<FilingStatus>(status), "unhandled.other_status");
    }
    // Two people can't both be on a single person's return.
    let two = filer(2025).add("person/p2");
    assert_eq!(two.eval::<found::OtherStatus>(), Ok(true));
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
                on(year, born).eval::<found::OlderOrBlind>(),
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
        starts_over::<found::HighIncome>(Money::dollars(200_000), |amount| {
            worker(year).set::<Agi>(amount)
        });
        starts_over::<found::HighIncome>(Money::dollars(200_000), |amount| {
            worker(year).set_on::<w2s::MedicareWages>("w2s/w1", amount)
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
    let no_wages = filer(2025).set::<Agi>(Money::dollars(50));
    assert_eq!(no_wages.eval::<found::LowEarnedIncome>(), Ok(false));
}

fn with_code(scenario: Scenario, row: &str, code: W2Code, amount: Money) -> Scenario {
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

#[test]
fn w2_boxes_that_stop_the_return() {
    let name = "unhandled.special_w2_box";
    let dollar = Money::dollars(1);
    stops(|s| s.set_on::<w2s::AllocatedTips>("w2s/w1", dollar), name);
    stops(
        |s| s.set_on::<w2s::DependentCareBenefits>("w2s/w1", dollar),
        name,
    );
    stops(
        |s| s.set_on::<w2s::NonqualifiedPlans>("w2s/w1", dollar),
        name,
    );
    stops(|s| s.set_on::<w2s::StatutoryEmployee>("w2s/w1", true), name);

    let name = "unhandled.special_w2_code";
    use W2Code::{A, B, C, D, DD, FF, GG, H, HH, II, J, K, L, M, N, P, Q, R, T, V, W, Y, Z};
    for code in [A, B, FF, H, K, M, N, Q, R, T, W, Z] {
        stops(|s| with_code(s, "c1", code, dollar), name);
    }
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
        scenario.add(about).set_on::<other::Kind>(about, kind)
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
    check::<interest_forms::EarlyWithdrawalPenalty>();
    check::<interest_forms::InvestmentExpenses>();
    check::<interest_forms::ForeignTax>();
    check::<interest_forms::TaxExemptInterest>();
    check::<interest_forms::PrivateActivityInterest>();
    check::<interest_forms::MarketDiscount>();
    check::<interest_forms::BondPremium>();
    check::<interest_forms::TreasuryBondPremium>();
    check::<interest_forms::TaxExemptBondPremium>();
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
    ] {
        assert!(empty.iter().any(|line| line == fact), "{fact}: {empty:?}");
    }
    let unlisted = worker(2025).set::<w2s::Complete>(false);
    assert_eq!(
        unlisted.blocked::<Refund>(),
        ["facts.w2s.complete of household"]
    );
}
