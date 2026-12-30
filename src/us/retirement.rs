//! Pensions, IRAs and other retirement plans, as on Form 1099-R.

use super::numbers::EarlyWithdrawalTaxRate;
use super::unhandled::{EarlyWithdrawalException, SpecialRetirement, TaxedIraMoney};
use super::{EarlyWithdrawalTax, IraDistributions, Pensions, found, person};
use crate::engine::{
    Eval, In, List, Money, Param, Person, Return, RoundTo, Rounding, Rule, any_known, join,
    outcomes, read_all, rule,
};
use crate::facts::person::HasTaxedIraMoney;
use crate::facts::retirement_forms::{
    CapitalGain, Code, Gross, Ira, MovedOrGiven, Other, RothRollover, Taxable,
    TaxableNotDetermined, UnrealizedAppreciation,
};
use crate::facts::{self, RetirementCode, RetirementForms};

/// Whether the code is for a payment that is taxed. A direct rollover (G) and a qualified payment
/// from a Roth IRA (Q) aren't.
pub fn is_taxed(code: RetirementCode) -> bool {
    use RetirementCode::{Early1, EarlyWithException2, Normal7};
    matches!(code, Early1 | EarlyWithException2 | Normal7)
}

fn filled(amount: Money) -> bool {
    amount != Money::ZERO
}

// All of box 1 is taxed, because the return stops for every exception in the instructions.
#[rule(
    fact = IraDistributions,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, lines 4a and 4b",
)]
fn ira_distributions(
    forms: List<RetirementForms, (Code, Ira, Gross)>,
    special: In<SpecialRetirement>,
    taxed: In<TaxedIraMoney>,
) -> Eval<Money> {
    read_all!(special, taxed)?;
    let total = forms.only(Code, is_taxed).only(Ira, |yes| yes).sum(Gross)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

// The taxable amount on the form may be used, though another way of working it out can be lower.
#[rule(
    fact = Pensions,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, lines 5a and 5b",
)]
fn pensions(
    forms: List<RetirementForms, (Code, Ira, Taxable)>,
    special: In<SpecialRetirement>,
) -> Eval<Money> {
    special.get()?;
    let total = forms
        .only(Code, is_taxed)
        .only(Ira, |yes| !yes)
        .sum(Taxable)?;
    Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
}

#[rule(
    fact = EarlyWithdrawalTax,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 2, line 8, Exception",
)]
fn early_withdrawal_tax(
    rate: Param<EarlyWithdrawalTaxRate>,
    iras: List<RetirementForms, (Code, Ira, Gross)>,
    plans: List<RetirementForms, (Code, Ira, Taxable)>,
    special: In<SpecialRetirement>,
    exception: In<EarlyWithdrawalException>,
) -> Eval<Money> {
    let (rate, ..) = read_all!(rate, special, exception)?;
    let early = |code| code == RetirementCode::Early1;
    let iras = iras.only(Code, early).only(Ira, |yes| yes).sum(Gross);
    let plans = plans.only(Code, early).only(Ira, |yes| !yes).sum(Taxable);
    let (iras, plans) = join(iras, plans)?;
    let taxable = (iras + plans).round(RoundTo::Dollar, Rounding::HalfUp);
    Ok((taxable * rate).round(RoundTo::Dollar, Rounding::HalfUp))
}

// Nobody is asked about exceptions unless they have an early withdrawal.
#[rule(
    fact = found::EarlyWithdrawalException,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, Schedule 2, line 8",
)]
fn early_withdrawal_exception(
    codes: List<RetirementForms, Code>,
    may_avoid: In<facts::MayAvoidEarlyWithdrawalTax>,
) -> Eval<bool> {
    if !codes.any(Code, |code| code == RetirementCode::Early1)? {
        return Ok(false);
    }
    may_avoid.get()
}

// Only asked of someone who took money out of an IRA.
#[rule(
    fact = person::TookAlreadyTaxedIraMoney,
    scope = Person,
    years = 2023..,
    cite = "Instructions for Form 1040, lines 4a and 4b, Exception 2",
)]
fn took_already_taxed_ira_money(
    forms: List<RetirementForms, (Code, Ira)>,
    taxed: In<HasTaxedIraMoney>,
) -> Eval<bool> {
    if forms.only(Code, is_taxed).only(Ira, |yes| yes).count()? == 0 {
        return Ok(false);
    }
    taxed.get()
}

#[rule(
    fact = found::TaxedIraMoney,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, lines 4a and 4b, Exception 2",
)]
fn taxed_ira_money(people: List<Person, person::TookAlreadyTaxedIraMoney>) -> Eval<bool> {
    people.any(person::TookAlreadyTaxedIraMoney, |yes| yes)
}

// The return stops when a plan's taxable amount isn't known, when an IRA's box 2a isn't the whole
// payment, and when a direct rollover is taxed.
#[rule(
    fact = found::SpecialRetirement,
    scope = Return,
    years = 2023..,
    cite = "Form 1099-R, Instructions for Recipient, boxes 1 to 10; \
            Instructions for Form 1040, lines 4a to 5b",
)]
#[expect(clippy::too_many_arguments, reason = "one for each thing to notice")]
fn special_retirement(
    codes: List<RetirementForms, Code>,
    moved: List<RetirementForms, MovedOrGiven>,
    gains: List<RetirementForms, CapitalGain>,
    appreciation: List<RetirementForms, UnrealizedAppreciation>,
    other: List<RetirementForms, Other>,
    roth: List<RetirementForms, RothRollover>,
    unclear: List<RetirementForms, (Code, Ira, TaxableNotDetermined)>,
    blank: List<RetirementForms, (Code, Ira, Gross, Taxable)>,
    ira_gross: List<RetirementForms, (Code, Ira, Gross, Taxable)>,
    ira_taxable: List<RetirementForms, (Code, Ira, Taxable)>,
    not_taxed: List<RetirementForms, (Code, Taxable)>,
) -> Eval<bool> {
    let blank = blank
        .only(Code, is_taxed)
        .only(Ira, |yes| !yes)
        .only(Gross, filled)
        .any(Taxable, |taxable| !filled(taxable));
    let ira_gross = ira_gross
        .only(Code, is_taxed)
        .only(Ira, |yes| yes)
        .only(Taxable, filled)
        .sum(Gross);
    let ira_taxable = ira_taxable
        .only(Code, is_taxed)
        .only(Ira, |yes| yes)
        .sum(Taxable);
    any_known([
        codes.any(Code, |code| code == RetirementCode::SomethingElse),
        moved.any(MovedOrGiven, |yes| yes),
        gains.any(CapitalGain, filled),
        appreciation.any(UnrealizedAppreciation, filled),
        other.any(Other, filled),
        roth.any(RothRollover, filled),
        unclear
            .only(Code, is_taxed)
            .only(Ira, |yes| !yes)
            .any(TaxableNotDetermined, |yes| yes),
        blank,
        join(ira_gross, ira_taxable).map(|(gross, taxable)| gross != taxable),
        not_taxed
            .only(Code, |code| !is_taxed(code))
            .any(Taxable, filled),
    ])
}

outcomes! {
    facts::RetirementCode {
        Early1 => EARLY_WITHDRAWAL_TAX,
        EarlyWithException2 => PENSIONS,
        Normal7 => PENSIONS,
        DirectRolloverG => "It isn't taxed. SPECIAL_RETIREMENT stops the return if box 2a says that some is.",
        RothQ => "It isn't taxed. SPECIAL_RETIREMENT stops the return if box 2a says that some is.",
        SomethingElse => SPECIAL_RETIREMENT,
    }
}

pub const RULES: &[Rule] = &[
    IRA_DISTRIBUTIONS,
    PENSIONS,
    EARLY_WITHDRAWAL_TAX,
    EARLY_WITHDRAWAL_EXCEPTION,
    TOOK_ALREADY_TAXED_IRA_MONEY,
    TAXED_IRA_MONEY,
    SPECIAL_RETIREMENT,
];

#[cfg(test)]
mod tests;
