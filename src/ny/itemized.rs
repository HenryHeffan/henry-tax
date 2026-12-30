//! New York's own itemized deductions, as on Form IT-196. They don't depend on whether the federal
//! return itemizes.

use super::numbers::{
    GiftsOnlyLowerRate, GiftsOnlyLowerStart, GiftsOnlyRate, GiftsOnlyStart, ItemizedCutPhaseIn,
    ItemizedCutRate, ItemizedCutStart, ItemizedFullCutRate, ItemizedLimitMost, ItemizedLimitRate,
    ItemizedLimitStart, ItemizedMedicalFloorRate, ItemizedSecondCutStart, UnionDuesFloorRate,
};
use super::{
    Agi, Deduction, ItemizedBeforeCuts, ItemizedDeductions, MedicalDeduction, StandardDeduction,
    UnionDues,
};
use crate::engine::{
    Eval, ExactAmount, In, List, Money, Param, Rate, Return, RoundTo, Rounding, Rule, join,
    read_all, rule,
};
use crate::facts::deductions::{Amount, Kind};
use crate::facts::{Box14Kind, DeductionKind, Deductions, FilingStatus, w2s};
use crate::us;
use crate::us::unhandled::{OtherDeductions, OtherStatus};

fn dollars(amount: ExactAmount) -> Money {
    amount.round(RoundTo::Dollar, Rounding::HalfUp)
}

/// A part of a whole, to four decimal places. Nothing if the whole is zero.
fn share(part: Money, whole: Money) -> Rate {
    Rate::ratio(part, whole, 4, Rounding::HalfUp).unwrap_or(Rate::ZERO)
}

#[rule(
    fact = MedicalDeduction,
    scope = Return,
    years = 2023..,
    cite = "Form IT-196, lines 1 to 4",
)]
fn medical_deduction(
    rate: Param<ItemizedMedicalFloorRate>,
    paid: In<us::MedicalExpenses>,
    federal_agi: In<us::Agi>,
) -> Eval<Money> {
    let (rate, paid, federal_agi) = read_all!(rate, paid, federal_agi)?;
    Ok((paid - dollars(federal_agi * rate)).max(Money::ZERO))
}

#[rule(
    fact = UnionDues,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-196, line 21",
)]
fn union_dues(
    on_w2s: List<w2s::Other, (w2s::other::Kind, w2s::other::Amount)>,
    listed: List<Deductions, (Kind, Amount)>,
) -> Eval<Money> {
    let on_w2s = on_w2s
        .only(w2s::other::Kind, |kind| kind == Box14Kind::UnionDues)
        .sum(w2s::other::Amount);
    let listed = listed
        .only(Kind, |kind| kind == DeductionKind::UnionDues)
        .sum(Amount);
    let (on_w2s, listed) = join(on_w2s, listed)?;
    Ok((on_w2s + listed).round(RoundTo::Dollar, Rounding::HalfUp))
}

// Income tax is added on line 5 and taken off on line 41, but it changes how much the limit on line
// 40 takes away. Union dues under the floor on line 27 are added back on line 44.
#[rule(
    fact = ItemizedBeforeCuts,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-196, lines 5 to 28 and 40 to 45, and Worksheet 2",
)]
#[expect(clippy::too_many_arguments, reason = "one for each line that is added")]
fn itemized_before_cuts(
    dues_rate: Param<UnionDuesFloorRate>,
    limit_start: Param<ItemizedLimitStart>,
    limit_rate: Param<ItemizedLimitRate>,
    limit_most: Param<ItemizedLimitMost>,
    status: In<FilingStatus>,
    federal_agi: In<us::Agi>,
    medical: In<MedicalDeduction>,
    income_tax: In<us::StateIncomeTaxPaid>,
    property_tax: In<us::PropertyTaxPaid>,
    interest: In<us::MortgageInterest>,
    gifts: In<us::CharitableGifts>,
    dues: In<UnionDues>,
    other: In<OtherDeductions>,
    other_status: In<OtherStatus>,
) -> Eval<Money> {
    let (numbers, (about, amounts)) = join(
        read_all!(dues_rate, limit_start, limit_rate, limit_most),
        join(
            read_all!(status, federal_agi, medical, dues, other, other_status),
            read_all!(income_tax, property_tax, interest, gifts),
        ),
    )?;
    let (dues_rate, limit_start, limit_rate, limit_most) = numbers;
    let (status, federal_agi, medical, dues, ..) = about;
    let (income_tax, property_tax, interest, gifts) = amounts;

    let dues_over = (dues - dollars(federal_agi * dues_rate)).max(Money::ZERO);
    let can_be_limited = income_tax + property_tax + interest + gifts + dues_over;
    let over = (federal_agi - limit_start(status)).max(Money::ZERO);
    let less = dollars(can_be_limited * limit_most).min(dollars(over * limit_rate));
    let total = medical + can_be_limited - less;

    let income_tax_lost = dollars(income_tax * share(less, can_be_limited));
    let dues_under = dollars(dues * (Rate::ONE - share(dues_over, dues)));
    // Rounding the share can take off a dollar or two more than there is.
    let left = (total - (income_tax - income_tax_lost)).max(Money::ZERO);
    Ok(left + dues_under)
}

#[rule(
    fact = ItemizedDeductions,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-196, lines 46 to 49",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each number on the worksheets"
)]
fn itemized_deductions(
    cut_start: Param<ItemizedCutStart>,
    cut_rate: Param<ItemizedCutRate>,
    phase_in: Param<ItemizedCutPhaseIn>,
    second_start: Param<ItemizedSecondCutStart>,
    full_rate: Param<ItemizedFullCutRate>,
    gifts_start: Param<GiftsOnlyStart>,
    gifts_rate: Param<GiftsOnlyRate>,
    gifts_lower_start: Param<GiftsOnlyLowerStart>,
    gifts_lower_rate: Param<GiftsOnlyLowerRate>,
    before: In<ItemizedBeforeCuts>,
    gifts: In<us::CharitableGifts>,
    agi: In<Agi>,
    status: In<FilingStatus>,
) -> Eval<Money> {
    let (before, gifts, agi, status) = read_all!(before, gifts, agi, status)?;
    let (cut_start, cut_rate, phase_in) = read_all!(cut_start, cut_rate, phase_in)?;
    let (second_start, full_rate) = read_all!(second_start, full_rate)?;
    let (gifts_start, gifts_rate) = read_all!(gifts_start, gifts_rate)?;
    let (lower_start, lower_rate) = read_all!(gifts_lower_start, gifts_lower_rate)?;

    if agi > lower_start {
        return Ok(dollars(gifts * lower_rate));
    }
    if agi > gifts_start {
        return Ok(dollars(gifts * gifts_rate));
    }
    if agi > second_start + phase_in {
        return Ok(before - dollars(before * full_rate));
    }
    let one_cut = dollars(before * cut_rate);
    let cut = |start: Money| {
        let over = (agi - start).max(Money::ZERO).min(phase_in);
        dollars(one_cut * share(over, phase_in))
    };
    Ok(before - (cut(cut_start(status)) + cut(second_start)))
}

#[rule(
    fact = Deduction,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-201, line 34",
)]
fn deduction(itemized: In<ItemizedDeductions>, standard: In<StandardDeduction>) -> Eval<Money> {
    let (itemized, standard) = read_all!(itemized, standard)?;
    Ok(itemized.max(standard))
}

pub const RULES: &[Rule] = &[
    MEDICAL_DEDUCTION,
    UNION_DUES,
    ITEMIZED_BEFORE_CUTS,
    ITEMIZED_DEDUCTIONS,
    DEDUCTION,
];

#[cfg(test)]
mod tests;
