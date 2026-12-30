//! Reading, writing and rounding exact decimals, shared by `Money` and `Rate`.

use std::fmt;
use std::num::NonZeroU128;

/// Enough for any real amount, and small enough that no calculation on it can overflow.
const MAX_WHOLE_DIGITS: usize = 12;

/// Why some text isn't an exact decimal that we accept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecimalError {
    /// Something other than an optional minus sign, digits, and a point with digits either side.
    Malformed,
    /// More than 12 digits before the point.
    TooLarge,
    /// More digits after the point than can be kept. Nothing is ever dropped silently.
    TooPrecise,
}

impl fmt::Display for DecimalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Malformed => "not a plain decimal number",
            Self::TooLarge => "more than 12 digits before the decimal point",
            Self::TooPrecise => "too many digits after the decimal point",
        })
    }
}

impl std::error::Error for DecimalError {}

/// Which way to round. Every method works on the size of the number and keeps its sign, so a loss
/// rounds exactly as a gain of the same size does.
///
/// 26 CFR 301.6102-1 covers rounding to dollars but only shows positive amounts. The spec lists
/// losses that end in exactly 50 cents as an open decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rounding {
    /// To the nearest, with an exact half going up (away from zero).
    HalfUp,
    /// To the next multiple up (away from zero), unless already exact.
    Up,
    /// Drops the remainder (toward zero).
    Down,
}

/// Divides, then rounds the quotient to a whole number.
pub(super) fn divide(number: i128, by: NonZeroU128, rounding: Rounding) -> i128 {
    let size = number.unsigned_abs();
    let whole = size / by;
    let rest = size % by;
    let up = match rounding {
        Rounding::HalfUp => rest >= by.get() - rest,
        Rounding::Up => rest > 0,
        Rounding::Down => false,
    };
    let size = i128::try_from(whole + u128::from(up)).unwrap_or(i128::MAX);
    size.saturating_mul(number.signum())
}

/// Reads text such as `-1234.5` as a whole number of units, `places` digits after the point.
pub(super) fn parse(text: &str, places: usize) -> Result<i128, DecimalError> {
    let (negative, size) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let (whole, fraction) = match size.split_once('.') {
        Some((_, "")) => return Err(DecimalError::Malformed),
        Some(parts) => parts,
        None => (size, ""),
    };
    let digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() || !digits(whole) || !digits(fraction) {
        return Err(DecimalError::Malformed);
    }
    if whole.len() > MAX_WHOLE_DIGITS {
        return Err(DecimalError::TooLarge);
    }
    if fraction.len() > places {
        return Err(DecimalError::TooPrecise);
    }
    let units: i128 = format!("{whole}{fraction:0<places$}")
        .parse()
        .map_err(|_| DecimalError::TooLarge)?;
    Ok(if negative { -units } else { units })
}

/// Splits units into a sign, the digits before the point, and the digits after it.
pub(super) fn parts(units: i128, places: usize) -> (&'static str, String, String) {
    let sign = if units < 0 { "-" } else { "" };
    let mut whole = format!("{:0>1$}", units.unsigned_abs(), places + 1);
    let fraction = whole.split_off(whole.len() - places);
    (sign, whole, fraction)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounding_around_a_half() {
        let ten = NonZeroU128::new(10).unwrap();
        // number, half up, up, down
        for (number, half_up, up, down) in [
            (0, 0, 0, 0),
            (1, 0, 1, 0),
            (14, 1, 2, 1),
            (15, 2, 2, 1),
            (16, 2, 2, 1),
            (20, 2, 2, 2),
            (-14, -1, -2, -1),
            (-15, -2, -2, -1),
        ] {
            assert_eq!(divide(number, ten, Rounding::HalfUp), half_up, "{number}");
            assert_eq!(divide(number, ten, Rounding::Up), up, "{number}");
            assert_eq!(divide(number, ten, Rounding::Down), down, "{number}");
        }
        // An odd divisor has no exact half.
        let three = NonZeroU128::new(3).unwrap();
        assert_eq!(divide(4, three, Rounding::HalfUp), 1);
        assert_eq!(divide(5, three, Rounding::HalfUp), 2);
    }

    #[test]
    fn dividing_the_extremes_does_not_panic() {
        let one = NonZeroU128::MIN;
        assert_eq!(divide(i128::MIN, one, Rounding::Up), -i128::MAX);
        assert_eq!(divide(i128::MAX, NonZeroU128::MAX, Rounding::Up), 1);
    }

    #[test]
    fn text_that_is_not_a_plain_decimal() {
        for text in [
            "", "-", ".", "5.", ".5", "+5", "1,000", "$5", " 5", "5 ", "1e3", "--5", "1.2.3",
            "1.-5", "٥", "NaN",
        ] {
            assert_eq!(parse(text, 2), Err(DecimalError::Malformed), "{text:?}");
        }
    }

    #[test]
    fn limits_on_digits() {
        assert_eq!(parse("999999999999.99", 2), Ok(99_999_999_999_999));
        assert_eq!(parse("1000000000000", 2), Err(DecimalError::TooLarge));
        assert_eq!(parse("1.005", 2), Err(DecimalError::TooPrecise));
        assert_eq!(parse("1.5", 2), Ok(150));
        assert_eq!(parse("-0.05", 2), Ok(-5));
        assert!(DecimalError::TooLarge.to_string().contains("12 digits"));
    }
}
