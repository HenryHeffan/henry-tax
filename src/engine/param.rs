//! Numbers that change every year, read from `params/`.

use super::blocked::{Blocked, Effect, Eval, Gap};
use super::fact::{FactKey, FactRef, Subject};
use super::money::{ExactAmount, Money, Rate};
use super::rule::{Input, Read, Source};

/// A yearly number, or a table of them. `params!` implements this.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a yearly number",
    note = "declare it with `params!`"
)]
pub trait Parameter {
    /// The number. If it differs by filing status, a function from the status to the number.
    type Value;
    const INFO: ParamInfo;

    fn for_year(year: u16) -> Option<Self::Value>;
}

/// Everything about a parameter that isn't its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamInfo {
    pub key: FactKey,
    pub about: &'static str,
    /// Each year it covers, and the source of that year's number.
    pub sources: &'static [(u16, &'static str)],
}

impl ParamInfo {
    pub fn source(&self, year: u16) -> Option<&'static str> {
        let (_, source) = self.sources.iter().find(|(known, _)| *known == year)?;
        Some(source)
    }
}

/// A yearly number, as a rule's input.
pub struct Param<P: Parameter>(Eval<P::Value>);

impl<P: Parameter> Param<P> {
    /// This year's number. It is only blocked if the ruleset wasn't checked.
    pub fn get(self) -> Eval<P::Value> {
        self.0
    }
}

impl<P: Parameter> Input for Param<P> {
    const READS: &'static [Read] = &[];
    const PARAMS: &'static [ParamInfo] = &[P::INFO];

    fn read(source: &dyn Source, subject: &Subject) -> Self {
        Self(P::for_year(source.year()).ok_or_else(|| {
            Blocked::unsupported(Gap {
                fact: FactRef::unchecked(P::INFO.key, subject.clone()),
                reason: "henry-tax doesn't have this number for this year",
                effect: Effect::Unclear,
            })
        }))
    }
}

/// Rates that apply to slices of an amount.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Brackets(&'static [(Money, Rate)]);

impl Brackets {
    /// Each slice starts just over an amount and has a rate. `params!` checks that the first
    /// starts at zero and that they go up.
    pub const fn new(slices: &'static [(Money, Rate)]) -> Self {
        Self(slices)
    }

    /// The tax on an amount, exactly. Zero for a negative amount.
    pub fn tax(self, amount: Money) -> ExactAmount {
        let ends = self.0.iter().skip(1).map(|(over, _)| *over);
        self.0
            .iter()
            .zip(ends.chain([amount]))
            .map(|((over, rate), end)| (amount.min(end) - *over).max(Money::ZERO) * *rate)
            .sum()
    }
}

/// A printed table of amounts, such as "over $8,500, $340 plus 4.5% of the excess".
///
/// Unlike [`Brackets`], each row starts from the amount that is printed. States round those, so
/// adding up the slices exactly would give a different answer. A rate of zero makes a plain table
/// of amounts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Schedule(&'static [(Money, Money, Rate)]);

impl Schedule {
    /// Each row holds the amount it starts just over, the printed amount, and the rate on the
    /// excess. `params!` checks that the first starts at zero and that they go up.
    pub const fn new(rows: &'static [(Money, Money, Rate)]) -> Self {
        Self(rows)
    }

    /// The table's answer, exactly. An amount of zero or less uses the first row, without a rate.
    pub fn at(self, amount: Money) -> ExactAmount {
        let mut rows = self.0.iter();
        let first = rows.next();
        let row = rows.rev().find(|(over, ..)| amount > *over).or(first);
        row.map_or(ExactAmount::ZERO, |(over, base, rate)| {
            ExactAmount::from(*base) + (amount - *over).max(Money::ZERO) * *rate
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedules() {
        const TENTH: Rate = Rate::billionths(100_000_000);
        const ROWS: &[(Money, Money, Rate)] = &[
            (Money::ZERO, Money::dollars(5), Rate::ZERO),
            (Money::dollars(100), Money::dollars(7), TENTH),
            (Money::dollars(200), Money::dollars(18), TENTH),
        ];
        let schedule = Schedule::new(ROWS);
        for (amount, answer) in [
            (Money::dollars(-50), Money::dollars(5)),
            (Money::ZERO, Money::dollars(5)),
            (Money::dollars(100), Money::dollars(5)),
            (Money::dollars(101), Money::cents(710)),
            (Money::dollars(200), Money::dollars(17)),
            // The printed amount, not what the row before adds up to.
            (Money::dollars(201), Money::cents(1_810)),
        ] {
            assert_eq!(schedule.at(amount), ExactAmount::from(answer), "{amount}");
        }
        assert_eq!(Schedule::new(&[]).at(Money::dollars(5)), ExactAmount::ZERO);
    }

    #[test]
    fn brackets() {
        const TENTH: Rate = Rate::billionths(100_000_000);
        const FIFTH: Rate = Rate::billionths(200_000_000);
        const SLICES: &[(Money, Rate)] = &[
            (Money::ZERO, Rate::ZERO),
            (Money::dollars(100), TENTH),
            (Money::dollars(200), FIFTH),
        ];
        let brackets = Brackets::new(SLICES);
        for (amount, tax) in [
            (Money::dollars(-50), Money::ZERO),
            (Money::ZERO, Money::ZERO),
            (Money::dollars(100), Money::ZERO),
            (Money::dollars(101), Money::cents(10)),
            (Money::dollars(200), Money::dollars(10)),
            (Money::dollars(201), Money::cents(1_020)),
            (Money::dollars(300), Money::dollars(30)),
        ] {
            assert_eq!(brackets.tax(amount), ExactAmount::from(tax), "{amount}");
        }
        assert_eq!(Brackets::new(&[]).tax(Money::dollars(5)), ExactAmount::ZERO);
    }
}
