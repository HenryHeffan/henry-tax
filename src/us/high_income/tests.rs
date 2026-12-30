use super::*;
use crate::engine::Fact;
use crate::scenario::Scenario;
use crate::us::tests::{filer, married, with_w2, worker};
use crate::us::{TotalPayments, TotalTax};

fn dollars_of<F: Fact<Value = Money>>(scenario: &Scenario) -> Money {
    scenario.eval::<F>().unwrap()
}

/// A single filer or a couple whose first W-2 has these amounts in boxes 5 and 6.
fn paid(couple: bool, wages: i64, withheld_cents: i64) -> Scenario {
    let scenario = if couple {
        married(worker(2025))
    } else {
        worker(2025)
    };
    scenario
        .set_on::<w2s::MedicareWages>("w2s/w1", Money::dollars(wages))
        .set_on::<w2s::MedicareWithheld>("w2s/w1", Money::cents(withheld_cents))
}

// Form 8959, line 7: 0.9% of what is over $200,000, or $250,000 for a couple.
#[test]
fn extra_medicare_tax() {
    for (couple, wages, tax) in [
        (false, 199_999, 0),
        (false, 200_000, 0),
        (false, 200_055, 0),
        (false, 200_056, 1),
        (false, 300_000, 900),
        (true, 250_000, 0),
        (true, 250_056, 1),
        (true, 300_000, 450),
    ] {
        let found = dollars_of::<AdditionalMedicareTax>(&paid(couple, wages, 0));
        assert_eq!(found, Money::dollars(tax), "{couple} {wages}");
    }
    let two = with_w2(paid(false, 150_000, 0), "w2", Money::ZERO, Money::ZERO)
        .set_on::<w2s::MedicareWages>("w2s/w2", Money::dollars(150_000));
    assert_eq!(
        dollars_of::<AdditionalMedicareTax>(&two),
        Money::dollars(900)
    );
}

// Lines 19 to 22: what is in box 6 above 1.45% of box 5.
#[test]
fn extra_medicare_tax_withheld() {
    for (couple, wages, withheld, extra) in [
        // 1.45% of 210,000 is 3,045, and 0.9% of 10,000 is 90.
        (false, 210_000, 313_500, 90),
        // A couple may owe none of it, and gets it all back.
        (true, 210_000, 313_500, 90),
        (true, 210_000, 304_500, 0),
        (true, 210_000, 300_000, 0),
        // Without the form there is nothing to compare.
        (false, 200_000, 300_000, 0),
        (false, 200_001, 300_000, 100),
    ] {
        let scenario = paid(couple, wages, withheld);
        let found = dollars_of::<AdditionalMedicareWithheld>(&scenario);
        assert_eq!(found, Money::dollars(extra), "{couple} {wages} {withheld}");
    }
    // The $7,000 of income tax withheld, and the 90.
    let payments = dollars_of::<TotalPayments>(&paid(true, 210_000, 313_500));
    assert_eq!(payments, Money::dollars(7_090));
    // One employer's pay can be on two W-2s: 1.45% of 230,000 is 3,335.
    let split = with_w2(paid(true, 120_000, 174_000), "w2", Money::ZERO, Money::ZERO)
        .set_on::<w2s::MedicareWages>("w2s/w2", Money::dollars(110_000))
        .set_on::<w2s::MedicareWithheld>("w2s/w2", Money::dollars(1_865));
    assert_eq!(
        dollars_of::<AdditionalMedicareWithheld>(&split),
        Money::dollars(270)
    );
    // Two jobs under $200,000 can still need the form.
    let two = with_w2(
        paid(false, 150_000, 217_600),
        "w2",
        Money::ZERO,
        Money::ZERO,
    )
    .set_on::<w2s::MedicareWages>("w2s/w2", Money::dollars(150_000))
    .set_on::<w2s::MedicareWithheld>("w2s/w2", Money::dollars(2_175));
    assert_eq!(
        dollars_of::<AdditionalMedicareWithheld>(&two),
        Money::dollars(1)
    );
}

// Form 8960, lines 13 to 17: 3.8% of the smaller of the income and what AGI is over by.
#[test]
fn tax_on_investment_income() {
    for (couple, agi, interest, tax) in [
        (false, 200_000, 1_000, 0),
        (false, 200_013, 1_000, 0),
        (false, 200_014, 1_000, 1),
        (false, 200_500, 1_000, 19),
        (false, 300_000, 1_000, 38),
        (true, 250_000, 1_000, 0),
        (true, 250_500, 1_000, 19),
    ] {
        let scenario = if couple {
            married(filer(2025))
        } else {
            filer(2025)
        };
        let scenario = scenario
            .set::<Agi>(Money::dollars(agi))
            .set::<TaxableInterest>(Money::dollars(interest));
        let found = dollars_of::<NetInvestmentIncomeTax>(&scenario);
        assert_eq!(found, Money::dollars(tax), "{couple} {agi}");
    }
}

// Form 6251, with the income tax set to nothing so that all of line 9 shows.
#[test]
fn minimum_tax() {
    let tax = |scenario: Scenario, income: i64| {
        let scenario = scenario
            .set::<Agi>(Money::dollars(income))
            .set::<IncomeTax>(Money::ZERO);
        dollars_of::<AlternativeMinimumTax>(&scenario)
    };
    for (year, exemption, phase_out, higher, subtract) in [
        (2023, 81_300, 578_150, 220_700, 4_414),
        (2024, 85_700, 609_350, 232_600, 4_652),
        (2025, 88_100, 626_350, 239_100, 4_782),
    ] {
        let check = |income: i64, cents: i64| {
            let expected = Money::cents(cents).round(RoundTo::Dollar, Rounding::HalfUp);
            assert_eq!(tax(filer(year), income), expected, "{year} {income}");
        };
        check(exemption, 0);
        check(exemption + 100, 2_600);
        check(exemption + higher, higher * 26);
        check(
            exemption + higher + 100,
            (higher + 100) * 28 - subtract * 100,
        );
        check(phase_out, (phase_out - exemption) * 28 - subtract * 100);
        // The exemption shrinks by $25 for the next $100, and is all gone four times as far out.
        check(
            phase_out + 100,
            (phase_out + 125 - exemption) * 28 - subtract * 100,
        );
        let gone = phase_out + exemption * 4;
        check(gone, gone * 28 - subtract * 100);
        check(gone + 100, (gone + 100) * 28 - subtract * 100);
    }
    // 200,000 - 137,000 = 63,000 for a couple in 2025, and 26% of it.
    assert_eq!(tax(married(filer(2025)), 200_000), Money::dollars(16_380));
}

// Part III. Income of 188,100 less the exemption of 88,100 leaves 100,000, and the income tax is set
// to nothing.
#[test]
fn minimum_tax_with_dividends() {
    let tax = |taxable: i64, lower: i64| {
        let scenario = filer(2025)
            .set::<MinimumTaxIncome>(Money::dollars(188_100))
            .set::<TaxableIncome>(Money::dollars(taxable))
            .set::<LowerRateIncome>(Money::dollars(lower))
            .set::<IncomeTax>(Money::ZERO);
        dollars_of::<AlternativeMinimumTax>(&scenario)
    };
    assert_eq!(tax(172_350, 0), Money::dollars(26_000));
    // 26% of 90,000 and 15% of 10,000.
    assert_eq!(tax(172_350, 10_000), Money::dollars(24_900));
    // Ordinary income of 40,000 leaves 8,350 at nothing: 26% of nothing, 15% of 91,650.
    assert_eq!(
        tax(172_350, 132_350),
        Money::cents(1_374_750).round(RoundTo::Dollar, Rounding::HalfUp)
    );
    // Ordinary income of 500,000 leaves 33,400 at 15%, and 66,600 at 20%.
    assert_eq!(tax(700_000, 200_000), Money::dollars(5_010 + 13_320));
}

#[test]
fn wages_alone_never_lead_to_minimum_tax() {
    for year in 2023..=2025 {
        for wages in [100_000, 250_000, 600_000, 1_000_000, 3_000_000] {
            for couple in [false, true] {
                let scenario = if couple {
                    married(filer(year))
                } else {
                    filer(year)
                };
                let scenario = with_w2(scenario, "w1", Money::dollars(wages), Money::ZERO);
                let found = dollars_of::<AlternativeMinimumTax>(&scenario);
                assert_eq!(found, Money::ZERO, "{year} {wages} {couple}");
            }
        }
    }
}

#[test]
fn they_all_count_in_the_total() {
    let scenario = worker(2025)
        .set::<IncomeTax>(Money::dollars(100))
        .set::<crate::us::NonrefundableCredits>(Money::dollars(104))
        .set::<AlternativeMinimumTax>(Money::dollars(7))
        .set::<AdditionalMedicareTax>(Money::dollars(20))
        .set::<NetInvestmentIncomeTax>(Money::dollars(50));
    // Credits can use up the minimum tax, but not the other two.
    assert_eq!(dollars_of::<TotalTax>(&scenario), Money::dollars(73));
}
