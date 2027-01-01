//! Exact money and rates. There is no floating point, and nothing rounds unless asked to.

use std::fmt;
use std::iter::Sum;
use std::num::{NonZeroU32, NonZeroU128};
use std::ops::{Add, Mul, Neg, Sub};
use std::str::FromStr;

use super::decimal::{self, DecimalError, Rounding};

const RATE_PLACES: usize = 9;
const RATE_ONE: i128 = 1_000_000_000;

/// A whole number of cents, which can be negative.
///
/// Amounts read from text are limited to 12 digits of dollars. From there, reaching the largest
/// value this can hold would take more than 10^20 additions. Arithmetic stops at that value
/// instead of panicking or wrapping around.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money {
    cents: i128,
}

impl Money {
    pub const ZERO: Self = Self { cents: 0 };

    pub const fn dollars(dollars: i64) -> Self {
        Self {
            cents: dollars as i128 * 100,
        }
    }

    pub const fn cents(cents: i64) -> Self {
        Self {
            cents: cents as i128,
        }
    }

    /// An amount for each of a number of things, such as a credit per child.
    pub fn times(self, count: u32) -> Self {
        Self {
            cents: self.cents.saturating_mul(count.into()),
        }
    }

    pub fn round(self, to: RoundTo, rounding: Rounding) -> Self {
        ExactAmount::from(self).round(to, rounding)
    }

    /// `part / whole` of this amount, which is only rounded once. A `Rate` would round the fraction
    /// first, and could lose an exact half.
    ///
    /// `None` if `whole` is zero.
    pub fn share(self, part: Self, whole: Self, to: RoundTo, rounding: Rounding) -> Option<Self> {
        let by = NonZeroU128::new(whole.cents.unsigned_abs())?.checked_mul(to.cents())?;
        let part = part.cents.checked_mul(whole.cents.signum())?;
        let multiples = decimal::divide(self.cents.checked_mul(part)?, by, rounding);
        Some(Self {
            cents: multiples.checked_mul(to.cents().get() as i128)?,
        })
    }
}

impl Add for Money {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self {
            cents: self.cents.saturating_add(other.cents),
        }
    }
}

impl Sub for Money {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self {
            cents: self.cents.saturating_sub(other.cents),
        }
    }
}

impl Neg for Money {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            cents: self.cents.saturating_neg(),
        }
    }
}

impl Sum for Money {
    fn sum<I: Iterator<Item = Self>>(amounts: I) -> Self {
        amounts.fold(Self::ZERO, Add::add)
    }
}

/// Reads dollars, such as `1234`, `1234.5` or `-1234.50`.
impl FromStr for Money {
    type Err = DecimalError;
    fn from_str(text: &str) -> Result<Self, DecimalError> {
        decimal::parse(text, 2).map(|cents| Self { cents })
    }
}

/// Writes dollars with both digits of the cents, such as `-1234.50`.
impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (sign, whole, fraction) = decimal::parts(self.cents, 2);
        write!(f, "{sign}{whole}.{fraction}")
    }
}

/// An exact decimal such as 0.0765, with up to 9 digits after the point.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rate {
    billionths: i128,
}

impl Rate {
    pub const ZERO: Self = Self { billionths: 0 };
    pub const ONE: Self = Self {
        billionths: RATE_ONE,
    };

    pub const fn billionths(billionths: i64) -> Self {
        Self {
            billionths: billionths as i128,
        }
    }

    /// `part / whole`, rounded to a number of decimal places the way a worksheet asks.
    ///
    /// `None` if `whole` is zero, or if there are more than 9 places.
    pub fn ratio(part: Money, whole: Money, places: u32, rounding: Rounding) -> Option<Self> {
        let spare_places = (RATE_PLACES as u32).checked_sub(places)?;
        let by = NonZeroU128::new(whole.cents.unsigned_abs())?;
        let part = part.cents.checked_mul(whole.cents.signum())?;
        let scaled = part.checked_mul(10_i128.pow(places))?;
        let rounded = decimal::divide(scaled, by, rounding);
        Some(Self {
            billionths: rounded.checked_mul(10_i128.pow(spare_places))?,
        })
    }
}

impl Add for Rate {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self {
            billionths: self.billionths.saturating_add(other.billionths),
        }
    }
}

impl Sub for Rate {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self {
            billionths: self.billionths.saturating_sub(other.billionths),
        }
    }
}

/// Reads a decimal, such as `0.0765`. Percentages such as `7.65%` are not accepted.
impl FromStr for Rate {
    type Err = DecimalError;
    fn from_str(text: &str) -> Result<Self, DecimalError> {
        decimal::parse(text, RATE_PLACES).map(|billionths| Self { billionths })
    }
}

/// Writes the shortest exact decimal, such as `0.0765` or `1`.
impl fmt::Display for Rate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (sign, whole, fraction) = decimal::parts(self.billionths, RATE_PLACES);
        match fraction.trim_end_matches('0') {
            "" => write!(f, "{sign}{whole}"),
            fraction => write!(f, "{sign}{whole}.{fraction}"),
        }
    }
}

/// Money multiplied by a rate, before rounding.
///
/// These can be added together exactly, as when several tax brackets make up one line. The only
/// way back to `Money` is to name a rounding method.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExactAmount {
    billionths_of_a_cent: i128,
}

impl ExactAmount {
    pub const ZERO: Self = Self {
        billionths_of_a_cent: 0,
    };

    pub fn round(self, to: RoundTo, rounding: Rounding) -> Money {
        let cents = to.cents();
        let by =
            cents.saturating_mul(NonZeroU128::new(RATE_ONE as u128).unwrap_or(NonZeroU128::MIN));
        let multiples = decimal::divide(self.billionths_of_a_cent, by, rounding);
        Money {
            cents: multiples.saturating_mul(cents.get() as i128),
        }
    }
}

impl From<Money> for ExactAmount {
    fn from(money: Money) -> Self {
        money * Rate::ONE
    }
}

impl Mul<Rate> for Money {
    type Output = ExactAmount;
    fn mul(self, rate: Rate) -> ExactAmount {
        ExactAmount {
            billionths_of_a_cent: self.cents.saturating_mul(rate.billionths),
        }
    }
}

impl Add for ExactAmount {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self {
            billionths_of_a_cent: self
                .billionths_of_a_cent
                .saturating_add(other.billionths_of_a_cent),
        }
    }
}

impl Sub for ExactAmount {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self {
            billionths_of_a_cent: self
                .billionths_of_a_cent
                .saturating_sub(other.billionths_of_a_cent),
        }
    }
}

impl Sum for ExactAmount {
    fn sum<I: Iterator<Item = Self>>(amounts: I) -> Self {
        amounts.fold(Self::ZERO, Add::add)
    }
}

/// What a rounded amount is a multiple of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundTo {
    Cent,
    Dollar,
    /// A multiple of several dollars, as in "round to the next $1,000".
    Dollars(NonZeroU32),
}

impl RoundTo {
    fn cents(self) -> NonZeroU128 {
        const HUNDRED: NonZeroU128 = NonZeroU128::MIN.saturating_add(99);
        match self {
            Self::Cent => NonZeroU128::MIN,
            Self::Dollar => HUNDRED,
            Self::Dollars(dollars) => HUNDRED.saturating_mul(dollars.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn rate(text: &str) -> Rate {
        text.parse().unwrap()
    }

    fn money(text: &str) -> Money {
        text.parse().unwrap()
    }

    fn any_money() -> impl Strategy<Value = Money> {
        (-99_999_999_999_999_i64..=99_999_999_999_999).prop_map(Money::cents)
    }

    fn any_rate() -> impl Strategy<Value = Rate> {
        (-10_000_000_000_i64..=10_000_000_000).prop_map(|n| Rate {
            billionths: n.into(),
        })
    }

    fn any_rounding() -> impl Strategy<Value = Rounding> {
        prop_oneof![
            Just(Rounding::HalfUp),
            Just(Rounding::Up),
            Just(Rounding::Down)
        ]
    }

    fn any_unit() -> impl Strategy<Value = RoundTo> {
        prop_oneof![
            Just(RoundTo::Cent),
            Just(RoundTo::Dollar),
            (1_u32..=10_000).prop_map(|n| RoundTo::Dollars(NonZeroU32::new(n).unwrap()))
        ]
    }

    #[test]
    fn text() {
        assert_eq!(money("60000.00"), Money::dollars(60_000));
        assert_eq!(money("-0.05"), Money::cents(-5));
        assert_eq!(Money::cents(-5).to_string(), "-0.05");
        assert_eq!(Money::ZERO.to_string(), "0.00");
        assert_eq!(Money::dollars(1_234).to_string(), "1234.00");
        assert_eq!(rate("0.0765").to_string(), "0.0765");
        assert_eq!(rate("-1.50").to_string(), "-1.5");
        assert_eq!(Rate::ONE.to_string(), "1");
        assert_eq!("7.65%".parse::<Rate>(), Err(DecimalError::Malformed));
        assert_eq!(
            "0.0000000001".parse::<Rate>(),
            Err(DecimalError::TooPrecise)
        );
    }

    #[test]
    fn rounding_to_dollars() {
        let half_up = |text| money(text).round(RoundTo::Dollar, Rounding::HalfUp);
        assert_eq!(half_up("10.49"), Money::dollars(10));
        assert_eq!(half_up("10.50"), Money::dollars(11));
        assert_eq!(half_up("-10.50"), Money::dollars(-11));

        let thousand = RoundTo::Dollars(NonZeroU32::new(1_000).unwrap());
        let up = |text| money(text).round(thousand, Rounding::Up);
        assert_eq!(up("0"), Money::ZERO);
        assert_eq!(up("0.01"), Money::dollars(1_000));
        assert_eq!(up("1000"), Money::dollars(1_000));
        assert_eq!(up("1000.01"), Money::dollars(2_000));
    }

    #[test]
    fn a_line_adds_exact_amounts_before_rounding() {
        // Each part is half a cent. Rounding them separately would give two cents.
        let part = Money::cents(1) * rate("0.5");
        assert_eq!(
            (part + part).round(RoundTo::Cent, Rounding::HalfUp),
            Money::cents(1)
        );
        assert_eq!(part.round(RoundTo::Cent, Rounding::HalfUp), Money::cents(1));
        assert_eq!((part - part), ExactAmount::ZERO);
        assert_eq!(
            [part, part, part].into_iter().sum::<ExactAmount>(),
            Money::cents(3) * rate("0.5")
        );
    }

    #[test]
    fn ratios() {
        let ratio = |a, b, places| {
            Rate::ratio(
                Money::dollars(a),
                Money::dollars(b),
                places,
                Rounding::HalfUp,
            )
        };
        assert_eq!(ratio(1, 3, 3), Some(rate("0.333")));
        assert_eq!(ratio(2, 3, 3), Some(rate("0.667")));
        assert_eq!(ratio(1, -2, 1), Some(rate("-0.5")));
        assert_eq!(ratio(-1, -2, 1), Some(rate("0.5")));
        assert_eq!(ratio(1, 3, 9), Some(rate("0.333333333")));
        assert_eq!(ratio(1, 3, 10), None);
        assert_eq!(ratio(1, 0, 3), None);
        assert_eq!(rate("0.25") + rate("0.75"), Rate::ONE);
        assert_eq!(Rate::ONE - rate("0.25"), rate("0.75"));
        assert_eq!(Rate::ZERO, rate("0"));
    }

    #[test]
    fn a_share_is_only_rounded_once() {
        let share = |amount, part, whole| {
            let [amount, part, whole] = [amount, part, whole].map(Money::dollars);
            amount.share(part, whole, RoundTo::Dollar, Rounding::HalfUp)
        };
        // Exactly 1,667.50. Five sixths as a decimal is a little less.
        assert_eq!(share(2_001, 50_000, 60_000), Some(Money::dollars(1_668)));
        assert_eq!(share(2_001, 10_000, 60_000), Some(Money::dollars(334)));
        assert_eq!(share(100, 1, 3), Some(Money::dollars(33)));
        assert_eq!(share(100, 1, -3), Some(Money::dollars(-33)));
        assert_eq!(share(100, 0, 3), Some(Money::ZERO));
        assert_eq!(share(100, 1, 0), None);
    }

    #[test]
    fn the_extremes_do_not_panic() {
        let most = Money { cents: i128::MAX };
        let least = Money { cents: i128::MIN };
        assert_eq!(most + most, most);
        assert_eq!(least - most, least);
        assert_eq!(-least, most);
        assert_eq!(most.times(2), most);
        assert_eq!(Rate::ratio(most, Money::cents(1), 9, Rounding::Up), None);
        assert_eq!(most.share(most, least, RoundTo::Cent, Rounding::Up), None);
        let _ = (most.to_string(), least.to_string());
        let _ = least.round(RoundTo::Dollars(NonZeroU32::MAX), Rounding::Up);
    }

    proptest! {
        #[test]
        fn money_text_round_trips(a in any_money()) {
            prop_assert_eq!(money(&a.to_string()), a);
        }

        #[test]
        fn rate_text_round_trips(r in any_rate()) {
            prop_assert_eq!(rate(&r.to_string()), r);
        }

        #[test]
        fn any_text_is_read_without_panicking(text in ".*") {
            let _ = text.parse::<Money>();
            let _ = text.parse::<Rate>();
        }

        #[test]
        fn addition_is_ordinary(a in any_money(), b in any_money(), c in any_money()) {
            prop_assert_eq!(a + b, b + a);
            prop_assert_eq!((a + b) + c, a + (b + c));
            prop_assert_eq!(a + b - b, a);
            prop_assert_eq!(a - b, a + -b);
            prop_assert_eq!([a, b, c].into_iter().sum::<Money>(), a + b + c);
            prop_assert_eq!(a.times(3), a + a + a);
        }

        #[test]
        fn rates_distribute_exactly(a in any_money(), b in any_money(), r in any_rate(), s in any_rate()) {
            prop_assert_eq!((a + b) * r, a * r + b * r);
            prop_assert_eq!(a * (r + s), a * r + a * s);
            prop_assert_eq!(a * (r - s), a * r - a * s);
        }

        #[test]
        fn rounding_gives_the_right_multiple(
            a in any_money(), r in any_rate(), to in any_unit(), how in any_rounding()
        ) {
            let exact = a * r;
            let rounded = exact.round(to, how);
            let unit = Money { cents: to.cents().get() as i128 };
            prop_assert_eq!(rounded.cents % unit.cents, 0);

            // The error, compared with one unit, both ignoring sign.
            let error = (ExactAmount::from(rounded) - exact).billionths_of_a_cent.abs();
            let one = ExactAmount::from(unit).billionths_of_a_cent;
            let grew = ExactAmount::from(rounded).billionths_of_a_cent.abs()
                >= exact.billionths_of_a_cent.abs();
            match how {
                Rounding::HalfUp => prop_assert!(error * 2 < one || (error * 2 == one && grew)),
                Rounding::Up => prop_assert!(error < one && grew),
                Rounding::Down => prop_assert!(error < one && (error == 0 || !grew)),
            }
        }

        #[test]
        fn rounding_twice_or_negating_changes_nothing(
            a in any_money(), to in any_unit(), how in any_rounding()
        ) {
            let once = a.round(to, how);
            prop_assert_eq!(once.round(to, how), once);
            prop_assert_eq!((-a).round(to, how), -once);
        }

        #[test]
        fn rounding_keeps_order(
            a in any_money(), b in any_money(), to in any_unit(), how in any_rounding()
        ) {
            let (low, high) = (a.min(b), a.max(b));
            prop_assert!(low.round(to, how) <= high.round(to, how));
        }
    }
}
