//! Every person, job and account here is invented.

use super::*;
use crate::engine::{Date, EntityId};
use crate::facts::PutMoneyInIra;
use crate::scenario::Scenario;
use crate::us::needs::Form8889;
use crate::us::tests::{filer, married, with_benefits, with_student_loan, with_w2};
use crate::us::{
    Agi, IncomeForBenefits, IraDeductionIncome, StudentLoanDeduction, TotalAdjustments,
};

const YEARS: [u16; 3] = [2023, 2024, 2025];
const ONE: &str = "person/p1";
const TWO: &str = "person/p2";

fn whole(dollars: i64) -> Money {
    Money::dollars(dollars)
}

fn deduction(scenario: &Scenario) -> Money {
    scenario.eval::<HsaDeduction>().unwrap()
}

fn job(year: u16) -> Scenario {
    with_w2(filer(year), "w1", whole(60_000), Money::ZERO).set::<HadHsa>(true)
}

fn put_in(scenario: Scenario, person: &str, amount: Money, coverage: HsaCoverage) -> Scenario {
    scenario
        .set::<HadHsa>(true)
        .set_on::<facts_person::HsaContributions>(person, amount)
        .set_on::<facts_person::HsaCoverage>(person, coverage)
        .set_on::<facts_person::HsaWithdrawals>(person, Money::ZERO)
        .set_on::<facts_person::HasUnusualHsa>(person, false)
}

/// Money that went in through the first job.
fn through_work(scenario: Scenario, amount: Money) -> Scenario {
    let about = "w2s.coded/w1/c1";
    scenario
        .add(about)
        .set_on::<Code>(about, W2Code::W)
        .set_on::<Amount>(about, amount)
}

fn born(scenario: Scenario, person: &str, year: u16, month: u8, day: u8) -> Scenario {
    scenario.set_on::<BirthDate>(person, Date::new(year, month, day).unwrap())
}

fn stop(name: &str) -> Vec<String> {
    vec![format!("unsupported us.unhandled.{name} of return/r1")]
}

fn couple(year: u16, first: (i64, HsaCoverage), second: (i64, HsaCoverage)) -> Scenario {
    let scenario = put_in(married(job(year)), ONE, whole(first.0), first.1);
    put_in(scenario, TWO, whole(second.0), second.1)
}

fn on(scenario: &Scenario, person: &str) -> [Money; 5] {
    [
        scenario.eval_on::<person::HsaLimitForCoverage>(person),
        scenario.eval_on::<person::HsaShare>(person),
        scenario.eval_on::<person::HsaMoreOnLine7>(person),
        scenario.eval_on::<person::HsaLimit>(person),
        scenario.eval_on::<person::HsaDeduction>(person),
    ]
    .map(Result::unwrap)
}

#[test]
fn only_what_applies_is_asked() {
    for year in YEARS {
        let none = with_w2(filer(year), "w1", whole(60_000), Money::ZERO);
        assert_eq!(deduction(&none), Money::ZERO);
        assert_eq!(none.eval::<Form8889>(), Ok(false));
    }
    let zero = job(2025).set::<facts_person::HsaContributions>(Money::ZERO);
    assert_eq!(
        zero.blocked::<HsaDeduction>(),
        [
            "facts.person.has_unusual_hsa of person/p1",
            "facts.person.hsa_withdrawals of person/p1"
        ]
    );
    // Nothing went in or out, but an earlier year can still matter.
    let zero = zero.set::<facts_person::HsaWithdrawals>(Money::ZERO);
    assert_eq!(
        zero.blocked::<HsaDeduction>(),
        ["facts.person.has_unusual_hsa of person/p1"]
    );
    let earlier = zero.clone().set::<facts_person::HasUnusualHsa>(true);
    assert_eq!(earlier.blocked::<HsaDeduction>(), stop("unusual_hsa"));
    let zero = zero.set::<facts_person::HasUnusualHsa>(false);
    assert_eq!(deduction(&zero), Money::ZERO);
    assert_eq!(zero.eval::<Form8889>(), Ok(false));
    // Someone who only took money out isn't asked about their plan.
    let spent = zero.set::<facts_person::HsaWithdrawals>(whole(400));
    assert_eq!(
        spent.blocked::<HsaDeduction>(),
        ["facts.person.hsa_only_for_medical of person/p1"]
    );
    // Someone who only put money in isn't asked what they spent it on.
    let saved = job(2025)
        .set::<facts_person::HsaContributions>(whole(100))
        .set::<facts_person::HsaWithdrawals>(Money::ZERO);
    assert_eq!(
        saved.blocked::<HsaDeduction>(),
        [
            "facts.person.has_unusual_hsa of person/p1",
            "facts.person.hsa_coverage of person/p1"
        ]
    );
}

#[test]
fn the_limit_depends_on_the_plan_and_age() {
    use HsaCoverage::{Family, JustMe};
    for (year, one, family) in [
        (2023, 3_850, 7_750),
        (2024, 4_150, 8_300),
        (2025, 4_300, 8_550),
    ] {
        for (coverage, limit) in [(JustMe, one), (Family, family)] {
            for (extra, most) in [(0, limit), (1_000, limit + 1_000)] {
                let at = |amount| {
                    let scenario = put_in(job(year), ONE, whole(amount), coverage);
                    if extra == 0 {
                        born(scenario, ONE, year - 54, 1, 2)
                    } else {
                        born(scenario, ONE, year - 55, 12, 31)
                    }
                };
                for amount in [most - 1, most] {
                    assert_eq!(deduction(&at(amount)), whole(amount));
                }
                assert_eq!(
                    at(most + 1).blocked::<TotalAdjustments>(),
                    stop("excess_hsa")
                );
            }
        }
        // On New Year's Day itself, nobody says which it is.
        let unclear = born(
            put_in(job(year), ONE, whole(100), JustMe),
            ONE,
            year - 54,
            1,
            1,
        );
        assert_eq!(unclear.blocked::<HsaDeduction>(), stop("unusual_hsa"));
    }
}

#[test]
fn money_through_work_uses_the_limit_too() {
    let both =
        |own, employer| through_work(put_in(job(2025), ONE, own, HsaCoverage::JustMe), employer);
    assert_eq!(deduction(&both(whole(1_300), whole(3_000))), whole(1_300));
    let over = both(whole(1_301), whole(3_000));
    assert_eq!(over.blocked::<TotalAdjustments>(), stop("excess_hsa"));
    // Only the employer's can be over, too.
    assert_eq!(deduction(&both(Money::ZERO, whole(4_300))), Money::ZERO);
    let over = both(Money::ZERO, whole(4_301));
    assert_eq!(over.blocked::<TotalAdjustments>(), stop("excess_hsa"));
    let only = both(Money::ZERO, whole(4_300));
    assert_eq!(only.eval::<Form8889>(), Ok(true));
    // Exactly at the limit, to the cent.
    let cents = both(Money::cents(130_050), Money::cents(299_950));
    assert!(cents.eval::<TotalAdjustments>().is_ok());
    let cents = both(Money::cents(130_051), Money::cents(299_950));
    assert_eq!(cents.blocked::<TotalAdjustments>(), stop("excess_hsa"));
    // A W-2 with the code needs the form, whatever the answer was.
    let unmentioned = both(Money::ZERO, whole(1)).set::<HadHsa>(false);
    assert_eq!(
        unmentioned.blocked::<HsaDeduction>(),
        stop("unmentioned_hsa")
    );
}

#[test]
fn a_couple_shares_one_family_limit() {
    use HsaCoverage::{Family, JustMe};
    for (year, family) in [(2023, 7_750), (2024, 8_300), (2025, 8_550)] {
        let half = family / 2;
        for (first, second, shares) in [
            (100, 100, (half, half)),
            (half, half, (half, half)),
            (half + 1, half - 1, (half + 1, half - 1)),
            (half - 1, half + 1, (half - 1, half + 1)),
            (family, 0, (family, 0)),
        ] {
            // A plan for one counts for both.
            for coverage in [Family, JustMe] {
                let scenario = couple(year, (first, Family), (second, coverage));
                assert_eq!(deduction(&scenario), whole(first + second));
                assert_eq!(on(&scenario, ONE)[1], whole(shares.0));
                assert_eq!(on(&scenario, TWO)[1], whole(shares.1));
            }
        }
        for (first, second) in [
            (half + 1, half),
            (half, half + 1),
            (family + 1, 0),
            (family, 1),
        ] {
            let over = couple(year, (first, Family), (second, Family));
            assert_eq!(over.blocked::<TotalAdjustments>(), stop("excess_hsa"));
        }
    }
    // Exactly at the limit, to the cent.
    let cents = |second| {
        let first = put_in(married(job(2025)), ONE, Money::cents(427_550), Family);
        put_in(first, TWO, Money::cents(second), Family)
    };
    assert!(cents(427_450).eval::<TotalAdjustments>().is_ok());
    let over = cents(427_451);
    assert_eq!(over.blocked::<TotalAdjustments>(), stop("excess_hsa"));
    // With a plan each, they have a limit each.
    let apart = couple(2025, (4_300, JustMe), (4_300, JustMe));
    assert_eq!(deduction(&apart), whole(8_600));
}

#[test]
fn the_extra_amount_for_age_is_not_shared() {
    use HsaCoverage::{Family, JustMe};
    let older = |first, second| {
        born(
            couple(2025, (first, Family), (second, Family)),
            ONE,
            1965,
            5,
            5,
        )
    };
    let most = older(9_550, 0);
    assert_eq!(
        on(&most, ONE),
        [8_550, 8_550, 1_000, 9_550, 9_550].map(whole)
    );
    let split = older(5_275, 4_275);
    assert_eq!(
        on(&split, ONE),
        [8_550, 4_275, 1_000, 5_275, 5_275].map(whole)
    );
    assert_eq!(on(&split, TWO), [8_550, 4_275, 0, 4_275, 4_275].map(whole));
    // The spouse can't use it.
    let over = older(0, 8_551);
    assert_eq!(over.blocked::<TotalAdjustments>(), stop("excess_hsa"));
    let both = born(older(5_275, 5_275), TWO, 1965, 5, 5);
    assert_eq!(deduction(&both), whole(10_550));
    // With a plan for one, it is part of line 3.
    let own = born(couple(2025, (5_300, JustMe), (0, JustMe)), ONE, 1965, 5, 5);
    assert_eq!(on(&own, ONE), [5_300, 5_300, 0, 5_300, 5_300].map(whole));
}

#[test]
fn what_needs_more_of_the_form_stops() {
    let usual = put_in(job(2025), ONE, whole(1_000), HsaCoverage::JustMe);
    for unusual in [
        usual
            .clone()
            .set::<facts_person::HsaCoverage>(HsaCoverage::Other),
        usual.clone().set::<facts_person::HasUnusualHsa>(true),
        usual
            .clone()
            .set::<facts_person::HsaWithdrawals>(whole(1))
            .set::<facts_person::HsaOnlyForMedical>(false),
    ] {
        assert_eq!(unusual.blocked::<HsaDeduction>(), stop("unusual_hsa"));
        assert_eq!(unusual.blocked::<Agi>(), stop("unusual_hsa"));
    }
    let spent = usual
        .set::<facts_person::HsaWithdrawals>(whole(700))
        .set::<facts_person::HsaOnlyForMedical>(true);
    assert_eq!(deduction(&spent), whole(1_000));
    assert_eq!(spent.eval::<Agi>(), Ok(whole(59_000)));
}

#[test]
fn it_lowers_the_income_for_other_worksheets() {
    let hsa = |scenario| put_in(scenario, ONE, whole(4_300), HsaCoverage::JustMe);
    let loan = with_student_loan(
        with_w2(filer(2025), "w1", whole(92_000), Money::ZERO),
        "s1",
        whole(1_500),
    );
    // 7,000 over 85,000 of a range of 15,000 loses 0.467, and 2,700 over loses 0.180.
    assert_eq!(loan.eval::<StudentLoanDeduction>(), Ok(whole(799)));
    assert_eq!(hsa(loan).eval::<StudentLoanDeduction>(), Ok(whole(1_230)));
    let ira = hsa(job(2025)).set::<PutMoneyInIra>(false);
    assert_eq!(ira.eval::<IraDeductionIncome>(), Ok(whole(55_700)));
    let benefits = with_benefits(
        with_w2(filer(2025), "w1", whole(20_000), Money::ZERO),
        "b1",
        whole(10_000),
    );
    assert_eq!(benefits.eval::<IncomeForBenefits>(), Ok(whole(25_000)));
    assert_eq!(hsa(benefits).eval::<IncomeForBenefits>(), Ok(whole(20_700)));
}

#[test]
fn money_belongs_to_whoever_has_the_job() {
    let scenario = couple(2025, (100, HsaCoverage::JustMe), (200, HsaCoverage::JustMe));
    let scenario = through_work(scenario, whole(4_000))
        .set_on::<w2s::Owner>("w2s/w1", EntityId::new("p2").unwrap());
    assert_eq!(
        scenario.eval_on::<person::EmployerHsa>(ONE),
        Ok(Money::ZERO)
    );
    assert_eq!(
        scenario.eval_on::<person::EmployerHsa>(TWO),
        Ok(whole(4_000))
    );
    assert_eq!(
        scenario.eval_on::<person::HsaLimitLeft>(TWO),
        Ok(whole(300))
    );
}

#[test]
fn someone_who_can_be_claimed_cannot_put_money_in() {
    for year in YEARS {
        let saver = put_in(job(year), ONE, whole(1_000), HsaCoverage::JustMe);
        assert!(saver.blocked::<crate::us::Refund>().is_empty());
        let claimed = saver.set::<crate::facts::person::CanBeClaimed>(true);
        assert_eq!(claimed.blocked::<crate::us::Refund>(), stop("unusual_hsa"));
    }
}
