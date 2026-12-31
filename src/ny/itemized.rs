//! New York's own itemized deductions, as on Form IT-196. They don't depend on whether the federal
//! return itemizes.

use super::numbers::{
    GiftsOnlyLowerRate, GiftsOnlyLowerStart, GiftsOnlyRate, GiftsOnlyStart, ItemizedCutPhaseIn,
    ItemizedCutRate, ItemizedCutStart, ItemizedFullCutRate, ItemizedLimitMost, ItemizedLimitRate,
    ItemizedLimitStart, ItemizedMedicalFloorRate, ItemizedSecondCutStart, UnionDuesFloorRate,
};
use super::{
    Agi, Deduction, IncomeTaxTakenOff, ItemizedAfterIncomeTax, ItemizedAfterLimit,
    ItemizedBeforeCuts, ItemizedCut, ItemizedDeductions, ItemizedOverLimit, ItemizedWithLimit,
    Itemizes, MayBeLimited, MedicalDeduction, MedicalFloor, StandardDeduction, UnionDues,
    UnionDuesAddedBack, UnionDuesFloor, UnionDuesOverFloor,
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
    fact = MedicalFloor,
    scope = Return,
    years = 2023..,
    cite = "Form IT-196, line 3",
)]
fn medical_floor(rate: Param<ItemizedMedicalFloorRate>, federal_agi: In<us::Agi>) -> Eval<Money> {
    let (rate, federal_agi) = read_all!(rate, federal_agi)?;
    Ok(dollars(federal_agi.max(Money::ZERO) * rate))
}

#[rule(
    fact = MedicalDeduction,
    scope = Return,
    years = 2023..,
    cite = "Form IT-196, line 4",
)]
fn medical_deduction(paid: In<us::MedicalExpenses>, floor: In<MedicalFloor>) -> Eval<Money> {
    let (paid, floor) = read_all!(paid, floor)?;
    Ok((paid - floor).max(Money::ZERO))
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

#[rule(
    fact = UnionDuesFloor,
    scope = Return,
    years = 2023..,
    cite = "Form IT-196, line 27",
)]
fn union_dues_floor(rate: Param<UnionDuesFloorRate>, federal_agi: In<us::Agi>) -> Eval<Money> {
    let (rate, federal_agi) = read_all!(rate, federal_agi)?;
    Ok(dollars(federal_agi.max(Money::ZERO) * rate))
}

#[rule(
    fact = UnionDuesOverFloor,
    scope = Return,
    years = 2023..,
    cite = "Form IT-196, line 28",
)]
fn union_dues_over_floor(dues: In<UnionDues>, floor: In<UnionDuesFloor>) -> Eval<Money> {
    let (dues, floor) = read_all!(dues, floor)?;
    Ok((dues - floor).max(Money::ZERO))
}

// Everything but medical costs has the limit for higher incomes.
#[rule(
    fact = ItemizedWithLimit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-196, line 40, Total itemized deductions worksheet, lines 2 and 3",
)]
fn itemized_with_limit(
    taxes: In<us::StateTaxesPaid>,
    interest: In<us::MortgageInterest>,
    gifts: In<us::CharitableGifts>,
    dues: In<UnionDuesOverFloor>,
    other: In<OtherDeductions>,
) -> Eval<Money> {
    let (taxes, interest, gifts, dues, _) = read_all!(taxes, interest, gifts, dues, other)?;
    Ok(taxes + interest + gifts + dues)
}

#[rule(
    fact = ItemizedOverLimit,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-196, line 40, Total itemized deductions worksheet, lines 4 to 9",
)]
fn itemized_over_limit(
    start: Param<ItemizedLimitStart>,
    rate: Param<ItemizedLimitRate>,
    most: Param<ItemizedLimitMost>,
    status: In<FilingStatus>,
    federal_agi: In<us::Agi>,
    with_limit: In<ItemizedWithLimit>,
    other_status: In<OtherStatus>,
) -> Eval<Money> {
    let (start, rate, most) = read_all!(start, rate, most)?;
    let (status, federal_agi, with_limit, _) =
        read_all!(status, federal_agi, with_limit, other_status)?;
    let over = (federal_agi - start(status)).max(Money::ZERO);
    Ok(dollars(with_limit * most).min(dollars(over * rate)))
}

// The form asks everyone about the lowest limit, which is for married people who file separately.
#[rule(
    fact = MayBeLimited,
    scope = Return,
    years = 2023..,
    cite = "Form IT-196, question above line 40",
)]
fn may_be_limited(start: Param<ItemizedLimitStart>, federal_agi: In<us::Agi>) -> Eval<bool> {
    let (start, federal_agi) = read_all!(start, federal_agi)?;
    Ok(federal_agi > start(FilingStatus::MarriedSeparate))
}

#[rule(
    fact = ItemizedAfterLimit,
    scope = Return,
    years = 2023..,
    cite = "Form IT-196, line 40",
)]
fn itemized_after_limit(
    medical: In<MedicalDeduction>,
    with_limit: In<ItemizedWithLimit>,
    over: In<ItemizedOverLimit>,
) -> Eval<Money> {
    let (medical, with_limit, over) = read_all!(medical, with_limit, over)?;
    Ok(medical + with_limit - over)
}

// Income tax is added on line 5 and taken off here, but it changes how much the limit on line 40
// takes away.
#[rule(
    fact = IncomeTaxTakenOff,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-196, line 41, and Worksheet 2",
)]
fn income_tax_taken_off(
    income_tax: In<us::StateIncomeTaxPaid>,
    with_limit: In<ItemizedWithLimit>,
    over: In<ItemizedOverLimit>,
) -> Eval<Money> {
    let (income_tax, with_limit, over) = read_all!(income_tax, with_limit, over)?;
    Ok(income_tax - dollars(income_tax * share(over, with_limit)))
}

// Rounding the share can take off a dollar or two more than there is.
#[rule(
    fact = ItemizedAfterIncomeTax,
    scope = Return,
    years = 2023..,
    cite = "Form IT-196, line 42",
)]
fn itemized_after_income_tax(
    total: In<ItemizedAfterLimit>,
    income_tax: In<IncomeTaxTakenOff>,
) -> Eval<Money> {
    let (total, income_tax) = read_all!(total, income_tax)?;
    Ok((total - income_tax).max(Money::ZERO))
}

#[rule(
    fact = UnionDuesAddedBack,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-196, line 44, letter K",
)]
fn union_dues_added_back(dues: In<UnionDues>, over: In<UnionDuesOverFloor>) -> Eval<Money> {
    let (dues, over) = read_all!(dues, over)?;
    Ok(dollars(dues * (Rate::ONE - share(over, dues))))
}

#[rule(
    fact = ItemizedBeforeCuts,
    scope = Return,
    years = 2023..,
    cite = "Form IT-196, line 45",
)]
fn itemized_before_cuts(
    left: In<ItemizedAfterIncomeTax>,
    dues: In<UnionDuesAddedBack>,
) -> Eval<Money> {
    let (left, dues) = read_all!(left, dues)?;
    Ok(left + dues)
}

// The worksheets set no minimum. The limit on line 40 can already have taken more off the gifts than
// this does, and then line 46 is less than zero.
#[rule(
    fact = ItemizedCut,
    scope = Return,
    years = 2023..=2024,
    cite = "Instructions for Form IT-196, line 46, and Worksheets 3 to 6",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each number on the worksheets"
)]
fn itemized_cut_v2023(
    cut_start: Param<ItemizedCutStart>,
    cut_rate: Param<ItemizedCutRate>,
    phase_in: Param<ItemizedCutPhaseIn>,
    second_start: Param<ItemizedSecondCutStart>,
    full_rate: Param<ItemizedFullCutRate>,
    gifts_start: Param<GiftsOnlyStart>,
    gifts_rate: Param<GiftsOnlyRate>,
    lower_start: Param<GiftsOnlyLowerStart>,
    lower_rate: Param<GiftsOnlyLowerRate>,
    gifts: In<us::CharitableGifts>,
    before: In<ItemizedBeforeCuts>,
    agi: In<Agi>,
    status: In<FilingStatus>,
) -> Eval<Money> {
    let (before, gifts, agi, status) = read_all!(before, gifts, agi, status)?;
    let (cut_start, cut_rate, phase_in) = read_all!(cut_start, cut_rate, phase_in)?;
    let (second_start, full_rate, gifts_start) = read_all!(second_start, full_rate, gifts_start)?;
    let (gifts_rate, lower_start, lower_rate) = read_all!(gifts_rate, lower_start, lower_rate)?;
    if agi > lower_start {
        return Ok(before - dollars(gifts * lower_rate));
    }
    if agi > gifts_start {
        return Ok(before - dollars(gifts * gifts_rate));
    }
    let starts = [cut_start(status), second_start];
    Ok(cut(before, agi, starts, phase_in, cut_rate, full_rate))
}

// Over the highest limits the line is now blank, because only gifts count.
#[rule(
    fact = ItemizedCut,
    scope = Return,
    years = 2025..,
    cite = "Instructions for Form IT-196 (2025), line 46, and Worksheets 3 and 4",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each number on the worksheets"
)]
fn itemized_cut_v2025(
    cut_start: Param<ItemizedCutStart>,
    cut_rate: Param<ItemizedCutRate>,
    phase_in: Param<ItemizedCutPhaseIn>,
    second_start: Param<ItemizedSecondCutStart>,
    full_rate: Param<ItemizedFullCutRate>,
    gifts_start: Param<GiftsOnlyStart>,
    before: In<ItemizedBeforeCuts>,
    agi: In<Agi>,
    status: In<FilingStatus>,
) -> Eval<Money> {
    let (before, agi, status) = read_all!(before, agi, status)?;
    let (cut_start, cut_rate, phase_in) = read_all!(cut_start, cut_rate, phase_in)?;
    let (second_start, full_rate, gifts_start) = read_all!(second_start, full_rate, gifts_start)?;
    if agi > gifts_start {
        return Ok(Money::ZERO);
    }
    let starts = [cut_start(status), second_start];
    Ok(cut(before, agi, starts, phase_in, cut_rate, full_rate))
}

/// The cut for incomes where more than gifts still counts.
fn cut(
    before: Money,
    agi: Money,
    starts: [Money; 2],
    phase_in: Money,
    rate: Rate,
    full_rate: Rate,
) -> Money {
    let [_, second_start] = starts;
    if agi > second_start + phase_in {
        return dollars(before * full_rate);
    }
    let one_cut = dollars(before * rate);
    let one = |start: Money| {
        let over = (agi - start).max(Money::ZERO).min(phase_in);
        dollars(one_cut * share(over, phase_in))
    };
    starts.map(one).into_iter().sum()
}

#[rule(
    fact = ItemizedDeductions,
    scope = Return,
    years = 2023..=2024,
    cite = "Instructions for Form IT-196, lines 47 to 49",
)]
fn itemized_deductions_v2023(before: In<ItemizedBeforeCuts>, cut: In<ItemizedCut>) -> Eval<Money> {
    let (before, cut) = read_all!(before, cut)?;
    Ok(before - cut)
}

#[rule(
    fact = ItemizedDeductions,
    scope = Return,
    years = 2025..,
    cite = "Instructions for Form IT-196 (2025), lines 47 to 49",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each number on the worksheets"
)]
fn itemized_deductions_v2025(
    gifts_start: Param<GiftsOnlyStart>,
    gifts_rate: Param<GiftsOnlyRate>,
    lower_start: Param<GiftsOnlyLowerStart>,
    lower_rate: Param<GiftsOnlyLowerRate>,
    before: In<ItemizedBeforeCuts>,
    cut: In<ItemizedCut>,
    gifts: In<us::CharitableGifts>,
    agi: In<Agi>,
) -> Eval<Money> {
    let (before, cut, gifts, agi) = read_all!(before, cut, gifts, agi)?;
    let (gifts_start, gifts_rate) = read_all!(gifts_start, gifts_rate)?;
    let (lower_start, lower_rate) = read_all!(lower_start, lower_rate)?;
    Ok(if agi > lower_start {
        dollars(gifts * lower_rate)
    } else if agi > gifts_start {
        dollars(gifts * gifts_rate)
    } else {
        before - cut
    })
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

#[rule(
    fact = Itemizes,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form IT-196, line 49",
)]
fn itemizes(itemized: In<ItemizedDeductions>, standard: In<StandardDeduction>) -> Eval<bool> {
    let (itemized, standard) = read_all!(itemized, standard)?;
    Ok(itemized > standard)
}

pub const RULES: &[Rule] = &[
    MEDICAL_FLOOR,
    MEDICAL_DEDUCTION,
    UNION_DUES,
    UNION_DUES_FLOOR,
    UNION_DUES_OVER_FLOOR,
    ITEMIZED_WITH_LIMIT,
    ITEMIZED_OVER_LIMIT,
    MAY_BE_LIMITED,
    ITEMIZED_AFTER_LIMIT,
    INCOME_TAX_TAKEN_OFF,
    ITEMIZED_AFTER_INCOME_TAX,
    UNION_DUES_ADDED_BACK,
    ITEMIZED_BEFORE_CUTS,
    ITEMIZED_CUT_V2023,
    ITEMIZED_CUT_V2025,
    ITEMIZED_DEDUCTIONS_V2023,
    ITEMIZED_DEDUCTIONS_V2025,
    DEDUCTION,
    ITEMIZES,
];

#[cfg(test)]
mod tests;
