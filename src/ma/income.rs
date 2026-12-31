//! Massachusetts income of each kind.

use super::detect::UNCLEAR_RETIREMENT;
use super::numbers::{BankInterestExemptionJoint, BankInterestExemptionSingle};
use super::unhandled::{
    NotResidentAllYear, OtherState, TaxExemptInterest, UnclearRetirement, UnclearWages,
};
use super::{
    AllInterestAndDividends, BankInterest, BankInterestExemption, BondFundDividends,
    ExemptBondIncome, ExemptPensions, Income, InterestAndDividends, IraDistributions, Pensions,
    TaxedBankInterest, UsBondInterest, Wages, found, unhandled,
};
use crate::engine::{
    Eval, In, List, Money, Param, Return, RoundTo, Rounding, Rule, join, outcomes, read_all, rule,
};
use crate::facts::retirement_forms::{Code, Gross, Ira, MassachusettsSource as Source, Taxable};
use crate::facts::w2s::{self, other};
use crate::facts::{
    self, Box14Kind, FilingStatus, InterestForms, MassachusettsSource, RetirementForms, W2s,
    interest_forms, massachusetts,
};
use crate::us;
use crate::us::retirement::is_taxed;
use crate::us::unhandled::{Nonresident, OtherStatus};

fn dollars(amount: Money) -> Money {
    amount.round(RoundTo::Dollar, Rounding::HalfUp)
}

// What a public employee pays into a pension is left out of federal wages. The return stops when
// that doesn't explain the state wages on a W-2.
#[rule(
    fact = Wages,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 3, \
            and State or Local Employees Contributing to Pension Plans",
)]
fn wages(
    forms: List<W2s, w2s::Wages>,
    pensions: List<w2s::Other, (other::Kind, other::Amount)>,
    federal: In<us::Wages>,
    unclear: In<UnclearWages>,
) -> Eval<Money> {
    read_all!(federal, unclear)?;
    let pensions = pensions
        .only(other::Kind, |kind| kind == Box14Kind::PublicPension414h)
        .sum(other::Amount);
    let (wages, pensions) = join(forms.sum(w2s::Wages), pensions)?;
    Ok(dollars(wages + pensions))
}

#[rule(
    fact = Pensions,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 4",
)]
fn pensions(
    forms: List<RetirementForms, (Code, Ira, Source, Taxable)>,
    federal: In<us::Pensions>,
    unclear: In<UnclearRetirement>,
) -> Eval<Money> {
    read_all!(federal, unclear)?;
    let total = forms
        .only(Code, is_taxed)
        .only(Ira, |yes| !yes)
        .only(Source, |source| source == MassachusettsSource::NeverTaxed)
        .sum(Taxable)?;
    Ok(dollars(total))
}

// Only the form needs this: "enter 0 in line 4 and note the source on the dotted line to the left."
#[rule(
    fact = ExemptPensions,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 4, Exempt Pensions",
)]
fn exempt_pensions(
    forms: List<RetirementForms, (Code, Ira, Source, Taxable)>,
    unclear: In<UnclearRetirement>,
) -> Eval<Money> {
    unclear.get()?;
    let total = forms
        .only(Code, is_taxed)
        .only(Ira, |yes| !yes)
        .only(Source, |source| {
            source == MassachusettsSource::GovernmentPension
        })
        .sum(Taxable)?;
    Ok(dollars(total))
}

// The worksheet takes off what Massachusetts taxed before, which stops the return.
#[rule(
    fact = IraDistributions,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Schedule X, line 2 worksheet",
)]
fn ira_distributions(
    forms: List<RetirementForms, (Code, Ira, Source, Gross)>,
    federal: In<us::IraDistributions>,
    unclear: In<UnclearRetirement>,
) -> Eval<Money> {
    read_all!(federal, unclear)?;
    let total = forms
        .only(Code, is_taxed)
        .only(Ira, |yes| yes)
        .only(Source, |source| source == MassachusettsSource::NeverTaxed)
        .sum(Gross)?;
    Ok(dollars(total))
}

// Interest on US bonds, in another box, isn't from an account at the bank.
#[rule(
    fact = BankInterest,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, line 5, Interest from Massachusetts Banks",
)]
fn bank_interest(
    forms: List<InterestForms, (interest_forms::Interest, interest_forms::MassachusettsBank)>,
) -> Eval<Money> {
    let total = forms
        .only(interest_forms::Interest, |amount| amount != Money::ZERO)
        .only(interest_forms::MassachusettsBank, |yes| yes)
        .sum(interest_forms::Interest)?;
    Ok(dollars(total))
}

#[rule(
    fact = BankInterestExemption,
    scope = Return,
    years = 2023..=2023,
    cite = "Form 1 (2023), line 5b",
)]
fn bank_interest_exemption(
    single: Param<BankInterestExemptionSingle>,
    joint: Param<BankInterestExemptionJoint>,
    status: In<FilingStatus>,
    other_status: In<OtherStatus>,
) -> Eval<Money> {
    let (single, joint, status, _) = read_all!(single, joint, status, other_status)?;
    Ok(if status == FilingStatus::MarriedJoint {
        joint
    } else {
        single
    })
}

#[rule(
    fact = TaxedBankInterest,
    scope = Return,
    years = 2023..=2023,
    cite = "Form 1 (2023), line 5",
)]
fn taxed_bank_interest_v2023(
    interest: In<BankInterest>,
    exempt: In<BankInterestExemption>,
) -> Eval<Money> {
    let (interest, exempt) = read_all!(interest, exempt)?;
    Ok((interest - exempt).max(Money::ZERO))
}

#[rule(
    fact = TaxedBankInterest,
    scope = Return,
    years = 2024..,
    cite = "Form 1, line 5; Form 1 Instructions (2024), Major 2024 Tax Changes, \
            Repeal of the Deduction of Interest from Massachusetts banks",
)]
fn taxed_bank_interest_v2024(interest: In<BankInterest>) -> Eval<Money> {
    interest.get()
}

// Social Security isn't taxed. The federal return stops for every other kind of income.
#[rule(
    fact = Income,
    scope = Return,
    years = 2023..,
    cite = "Form 1, lines 3 to 10",
)]
#[expect(clippy::too_many_arguments, reason = "one for each line that is added")]
fn income(
    wages: In<Wages>,
    pensions: In<Pensions>,
    interest: In<TaxedBankInterest>,
    unemployment: In<us::Unemployment>,
    iras: In<IraDistributions>,
    federal: In<us::Agi>,
    resident: In<NotResidentAllYear>,
    other_state: In<OtherState>,
    nonresident: In<Nonresident>,
) -> Eval<Money> {
    read_all!(federal, resident, other_state, nonresident)?;
    let (wages, pensions, interest, unemployment, iras) =
        read_all!(wages, pensions, interest, unemployment, iras)?;
    Ok(wages + pensions + interest + unemployment + iras)
}

#[rule(
    fact = AllInterestAndDividends,
    scope = Return,
    years = 2023..,
    cite = "Schedule B, lines 1 to 4",
)]
fn all_interest_and_dividends(
    interest: In<us::TaxableInterest>,
    dividends: In<us::OrdinaryDividends>,
    tax_exempt: In<TaxExemptInterest>,
) -> Eval<Money> {
    let (interest, dividends, _) = read_all!(interest, dividends, tax_exempt)?;
    Ok(interest + dividends)
}

#[rule(
    fact = UsBondInterest,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Schedule B, line 6a, Interest on U.S. debt obligations",
)]
fn us_bond_interest(forms: List<InterestForms, interest_forms::UsBondInterest>) -> Eval<Money> {
    Ok(dollars(forms.sum(interest_forms::UsBondInterest)?))
}

#[rule(
    fact = BondFundDividends,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Schedule B, line 6a, Any exempt portion of interest or dividends from a mutual fund",
)]
fn bond_fund_dividends(
    any: In<found::BondFundDividends>,
    amount: In<massachusetts::BondFundDividends>,
    over_total: In<unhandled::BondFundDividends>,
) -> Eval<Money> {
    if !any.get()? {
        return Ok(Money::ZERO);
    }
    let (amount, _) = read_all!(amount, over_total)?;
    Ok(dollars(amount))
}

// The separate sheet shows each part in whole dollars, but the cents are added before rounding.
#[rule(
    fact = ExemptBondIncome,
    scope = Return,
    years = 2023..,
    cite = "Form 1 Instructions, Schedule B, line 6a",
)]
fn exempt_bond_income(
    any: In<found::BondFundDividends>,
    interest: List<InterestForms, interest_forms::UsBondInterest>,
    dividends: In<massachusetts::BondFundDividends>,
    over_total: In<unhandled::BondFundDividends>,
) -> Eval<Money> {
    let interest = interest.sum(interest_forms::UsBondInterest);
    let dividends = any.get().and_then(|any| {
        if any {
            join(dividends.get(), over_total.get()).map(|(dividends, _)| dividends)
        } else {
            Ok(Money::ZERO)
        }
    });
    let (interest, dividends) = join(interest, dividends)?;
    let total = interest + dividends;
    Ok(dollars(total))
}

#[rule(
    fact = InterestAndDividends,
    scope = Return,
    years = 2023..,
    cite = "Schedule B, lines 5 to 9 and 29 to 35",
)]
fn interest_and_dividends(
    all: In<AllInterestAndDividends>,
    banks: In<BankInterest>,
    exempt: In<ExemptBondIncome>,
) -> Eval<Money> {
    let (all, banks, exempt) = read_all!(all, banks, exempt)?;
    Ok((all - banks - exempt).max(Money::ZERO))
}

outcomes! {
    facts::MassachusettsSource {
        GovernmentPension => "It isn't taxed. UNCLEAR_RETIREMENT stops the return if it is in an IRA.",
        NeverTaxed => PENSIONS,
        SomethingElse => UNCLEAR_RETIREMENT,
    }
}

pub const RULES: &[Rule] = &[
    WAGES,
    PENSIONS,
    EXEMPT_PENSIONS,
    IRA_DISTRIBUTIONS,
    BANK_INTEREST,
    BANK_INTEREST_EXEMPTION,
    TAXED_BANK_INTEREST_V2023,
    TAXED_BANK_INTEREST_V2024,
    INCOME,
    ALL_INTEREST_AND_DIVIDENDS,
    US_BOND_INTEREST,
    BOND_FUND_DIVIDENDS,
    EXEMPT_BOND_INCOME,
    INTEREST_AND_DIVIDENDS,
];
