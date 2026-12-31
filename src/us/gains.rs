//! Sales of investments, and losses from earlier years.

use super::found;
use super::numbers::CapitalLossLimit;
use super::unhandled::{SpecialDividends, UnusualSales};
use super::{
    CapitalGain, CapitalGainDistributions, HasLongTermGain, HasNoLowerRates,
    HasOnlyQualifiedDividends, HasOverallGain, HasOverallLoss, LongLossCarried, LongTermCost,
    LongTermGain, LongTermProceeds, LongTermSalesGain, OtherIncome, OverallGain,
    QualifiedDividends, ShortLossCarried, ShortTermCost, ShortTermGain, ShortTermProceeds,
    ShortTermSalesGain, needs,
};
use crate::engine::{
    Eval, In, List, Money, Param, Return, RoundTo, Rounding, Rule, any_known, read_all, rule,
};
use crate::facts::{self, BrokerForms, DividendForms, FilingStatus, broker_forms, dividend_forms};

fn dollars(amount: Money) -> Money {
    amount.round(RoundTo::Dollar, Rounding::HalfUp)
}

/// Whether a box has anything in it.
fn filled(amount: Money) -> bool {
    amount != Money::ZERO
}

// Boxes 2b to 2d need more worksheets, so they stop the return.
#[rule(
    fact = CapitalGainDistributions,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 7 (line 7a in 2025), Exception 1; \
            Schedule D (Form 1040), line 13",
)]
fn capital_gain_distributions(
    forms: List<DividendForms, dividend_forms::CapitalGain>,
    special: In<SpecialDividends>,
    other: In<OtherIncome>,
) -> Eval<Money> {
    read_all!(special, other)?;
    Ok(dollars(forms.sum(dividend_forms::CapitalGain)?))
}

#[rule(
    fact = needs::ScheduleD,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Form 1040, line 7 (line 7a in 2025), Exceptions 1 and 2",
)]
fn needs_schedule_d(
    forms: List<BrokerForms, broker_forms::NeedsForm8949>,
    carried: In<facts::HasCapitalLossCarryover>,
) -> Eval<bool> {
    any_known([forms.count().map(|forms| forms > 0), carried.get()])
}

// A state's tax on sales isn't on any state form that we fill in. A loss from an earlier year that was
// entered with a minus sign would count as a gain.
#[rule(
    fact = found::UnusualSales,
    scope = Return,
    years = 2023..,
    cite = "Instructions for Schedule D (Form 1040), Lines 1a and 8a, Wash Sales, \
            and Disposal of QOF Investment",
)]
#[expect(
    clippy::too_many_arguments,
    reason = "one for each thing that stops it"
)]
fn unusual_sales(
    needs: In<needs::ScheduleD>,
    more: List<BrokerForms, broker_forms::NeedsForm8949>,
    special: List<BrokerForms, broker_forms::HasSpecialSales>,
    withheld: List<BrokerForms, broker_forms::StateWithheld>,
    fund: In<facts::HadOpportunityFund>,
    carried: In<facts::HasCapitalLossCarryover>,
    short: In<facts::ShortLossCarryover>,
    long: In<facts::LongLossCarryover>,
) -> Eval<bool> {
    if !needs.get()? {
        return Ok(false);
    }
    let negative = |amount: Eval<Money>| amount.map(|amount| amount < Money::ZERO);
    any_known([
        more.any(broker_forms::NeedsForm8949, |yes| yes),
        special.any(broker_forms::HasSpecialSales, |yes| yes),
        withheld.any(broker_forms::StateWithheld, filled),
        fund.get(),
        carried.get().and_then(|some| {
            if some {
                any_known([negative(short.get()), negative(long.get())])
            } else {
                Ok(false)
            }
        }),
    ])
}

#[rule(
    fact = ShortTermProceeds,
    scope = Return,
    years = 2023..,
    cite = "Schedule D (Form 1040), line 1a, column (d)",
)]
fn short_term_proceeds(forms: List<BrokerForms, broker_forms::ShortProceeds>) -> Eval<Money> {
    Ok(dollars(forms.sum(broker_forms::ShortProceeds)?))
}

#[rule(
    fact = ShortTermCost,
    scope = Return,
    years = 2023..,
    cite = "Schedule D (Form 1040), line 1a, column (e)",
)]
fn short_term_cost(forms: List<BrokerForms, broker_forms::ShortCost>) -> Eval<Money> {
    Ok(dollars(forms.sum(broker_forms::ShortCost)?))
}

#[rule(
    fact = LongTermProceeds,
    scope = Return,
    years = 2023..,
    cite = "Schedule D (Form 1040), line 8a, column (d)",
)]
fn long_term_proceeds(forms: List<BrokerForms, broker_forms::LongProceeds>) -> Eval<Money> {
    Ok(dollars(forms.sum(broker_forms::LongProceeds)?))
}

#[rule(
    fact = LongTermCost,
    scope = Return,
    years = 2023..,
    cite = "Schedule D (Form 1040), line 8a, column (e)",
)]
fn long_term_cost(forms: List<BrokerForms, broker_forms::LongCost>) -> Eval<Money> {
    Ok(dollars(forms.sum(broker_forms::LongCost)?))
}

#[rule(
    fact = ShortTermSalesGain,
    scope = Return,
    years = 2023..,
    cite = "Schedule D (Form 1040), line 1a, column (h)",
)]
fn short_term_sales_gain(proceeds: In<ShortTermProceeds>, cost: In<ShortTermCost>) -> Eval<Money> {
    let (proceeds, cost) = read_all!(proceeds, cost)?;
    Ok(proceeds - cost)
}

#[rule(
    fact = LongTermSalesGain,
    scope = Return,
    years = 2023..,
    cite = "Schedule D (Form 1040), line 8a, column (h)",
)]
fn long_term_sales_gain(proceeds: In<LongTermProceeds>, cost: In<LongTermCost>) -> Eval<Money> {
    let (proceeds, cost) = read_all!(proceeds, cost)?;
    Ok(proceeds - cost)
}

#[rule(
    fact = ShortLossCarried,
    scope = Return,
    years = 2023..,
    cite = "Schedule D (Form 1040), line 6",
)]
fn short_loss_carried(
    has_some: In<facts::HasCapitalLossCarryover>,
    amount: In<facts::ShortLossCarryover>,
) -> Eval<Money> {
    if has_some.get()? {
        Ok(dollars(amount.get()?))
    } else {
        Ok(Money::ZERO)
    }
}

#[rule(
    fact = LongLossCarried,
    scope = Return,
    years = 2023..,
    cite = "Schedule D (Form 1040), line 14",
)]
fn long_loss_carried(
    has_some: In<facts::HasCapitalLossCarryover>,
    amount: In<facts::LongLossCarryover>,
) -> Eval<Money> {
    if has_some.get()? {
        Ok(dollars(amount.get()?))
    } else {
        Ok(Money::ZERO)
    }
}

#[rule(
    fact = ShortTermGain,
    scope = Return,
    years = 2023..,
    cite = "Schedule D (Form 1040), line 7",
)]
fn short_term_gain(
    sales: In<ShortTermSalesGain>,
    carried: In<ShortLossCarried>,
    unusual: In<UnusualSales>,
) -> Eval<Money> {
    let (sales, carried, _) = read_all!(sales, carried, unusual)?;
    Ok(sales - carried)
}

#[rule(
    fact = LongTermGain,
    scope = Return,
    years = 2023..,
    cite = "Schedule D (Form 1040), line 15",
)]
fn long_term_gain(
    sales: In<LongTermSalesGain>,
    distributions: In<CapitalGainDistributions>,
    carried: In<LongLossCarried>,
    unusual: In<UnusualSales>,
) -> Eval<Money> {
    let (sales, distributions, carried, _) = read_all!(sales, distributions, carried, unusual)?;
    Ok(sales + distributions - carried)
}

#[rule(
    fact = OverallGain,
    scope = Return,
    years = 2023..,
    cite = "Schedule D (Form 1040), line 16",
)]
fn overall_gain(short: In<ShortTermGain>, long: In<LongTermGain>) -> Eval<Money> {
    let (short, long) = read_all!(short, long)?;
    Ok(short + long)
}

// Without sales or losses from earlier years this is just what funds paid out.
#[rule(
    fact = CapitalGain,
    scope = Return,
    years = 2023..,
    cite = "Form 1040, line 7 (line 7a in 2025); Schedule D (Form 1040), lines 16 and 21",
)]
fn capital_gain(
    limit: Param<CapitalLossLimit>,
    overall: In<OverallGain>,
    status: In<FilingStatus>,
) -> Eval<Money> {
    let (limit, overall) = read_all!(limit, overall)?;
    if overall >= Money::ZERO {
        return Ok(overall);
    }
    Ok(overall.max(Money::ZERO - limit(status.get()?)))
}

#[rule(
    fact = HasOverallGain,
    scope = Return,
    years = 2023..,
    cite = "Schedule D (Form 1040), lines 16 and 17",
)]
fn has_overall_gain(overall: In<OverallGain>) -> Eval<bool> {
    Ok(overall.get()? > Money::ZERO)
}

#[rule(
    fact = HasLongTermGain,
    scope = Return,
    years = 2023..,
    cite = "Schedule D (Form 1040), lines 17 and 20",
)]
fn has_long_term_gain(long: In<LongTermGain>, overall: In<OverallGain>) -> Eval<bool> {
    let (long, overall) = read_all!(long, overall)?;
    Ok(long > Money::ZERO && overall > Money::ZERO)
}

#[rule(
    fact = HasOverallLoss,
    scope = Return,
    years = 2023..,
    cite = "Schedule D (Form 1040), line 21",
)]
fn has_overall_loss(overall: In<OverallGain>) -> Eval<bool> {
    Ok(overall.get()? < Money::ZERO)
}

#[rule(
    fact = HasOnlyQualifiedDividends,
    scope = Return,
    years = 2023..,
    cite = "Schedule D (Form 1040), line 22, Yes",
)]
fn has_only_qualified_dividends(
    gain: In<HasLongTermGain>,
    dividends: In<QualifiedDividends>,
) -> Eval<bool> {
    let (gain, dividends) = read_all!(gain, dividends)?;
    Ok(!gain && dividends != Money::ZERO)
}

#[rule(
    fact = HasNoLowerRates,
    scope = Return,
    years = 2023..,
    cite = "Schedule D (Form 1040), line 22, No",
)]
fn has_no_lower_rates(gain: In<HasLongTermGain>, dividends: In<QualifiedDividends>) -> Eval<bool> {
    let (gain, dividends) = read_all!(gain, dividends)?;
    Ok(!gain && dividends == Money::ZERO)
}

pub const RULES: &[Rule] = &[
    CAPITAL_GAIN_DISTRIBUTIONS,
    NEEDS_SCHEDULE_D,
    UNUSUAL_SALES,
    SHORT_TERM_PROCEEDS,
    SHORT_TERM_COST,
    LONG_TERM_PROCEEDS,
    LONG_TERM_COST,
    SHORT_TERM_SALES_GAIN,
    LONG_TERM_SALES_GAIN,
    SHORT_LOSS_CARRIED,
    LONG_LOSS_CARRIED,
    SHORT_TERM_GAIN,
    LONG_TERM_GAIN,
    OVERALL_GAIN,
    CAPITAL_GAIN,
    HAS_OVERALL_GAIN,
    HAS_LONG_TERM_GAIN,
    HAS_OVERALL_LOSS,
    HAS_ONLY_QUALIFIED_DIVIDENDS,
    HAS_NO_LOWER_RATES,
];

#[cfg(test)]
mod tests;
