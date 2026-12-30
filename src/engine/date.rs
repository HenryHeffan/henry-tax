//! Calendar dates. There is no "today": a rule that needs one reads it as a fact.

use std::fmt;
use std::str::FromStr;

/// A day in the ordinary calendar, such as a birth date. Earlier dates are smaller.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: u16,
    month: u8,
    day: u8,
}

/// The text isn't a real date written like `1990-04-12`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotADate;

impl fmt::Display for NotADate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not a real date written like 1990-04-12")
    }
}

impl std::error::Error for NotADate {}

impl Date {
    /// `None` if there is no such day.
    pub const fn new(year: u16, month: u8, day: u8) -> Option<Self> {
        let leap = year.is_multiple_of(4) && !year.is_multiple_of(100) || year.is_multiple_of(400);
        let days = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => return None,
        };
        if year == 0 || year > 9999 || day == 0 || day > days {
            return None;
        }
        Some(Self { year, month, day })
    }

    pub const fn year(self) -> u16 {
        self.year
    }

    pub const fn month(self) -> u8 {
        self.month
    }

    pub const fn day(self) -> u8 {
        self.day
    }
}

impl FromStr for Date {
    type Err = NotADate;

    fn from_str(text: &str) -> Result<Self, NotADate> {
        let shape = text.bytes().enumerate().all(|(at, byte)| match at {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        });
        if text.len() != 10 || !shape {
            return Err(NotADate);
        }
        let mut parts = text.splitn(3, '-');
        let mut next = || parts.next()?.parse::<u16>().ok();
        let (year, month, day) = (next(), next(), next());
        let small = |part: Option<u16>| part.and_then(|part| u8::try_from(part).ok());
        match (year, small(month), small(day)) {
            (Some(year), Some(month), Some(day)) => Self::new(year, month, day).ok_or(NotADate),
            _ => Err(NotADate),
        }
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_dates_only() {
        for good in [
            "1990-04-12",
            "2024-02-29",
            "2000-02-29",
            "2023-12-31",
            "0001-01-01",
        ] {
            assert_eq!(good.parse::<Date>().unwrap().to_string(), good);
        }
        for bad in [
            "",
            "1990-4-12",
            "1990-04-1",
            "90-04-12",
            "1990/04/12",
            "1990-04-12 ",
            "+990-04-12",
            "1990-00-12",
            "1990-13-12",
            "1990-04-00",
            "1990-04-31",
            "1990-01-32",
            "2023-02-29",
            "1900-02-29",
            "2024-02-30",
            "0000-01-01",
            "１990-04-1",
        ] {
            assert_eq!(bad.parse::<Date>(), Err(NotADate), "{bad}");
        }
        assert_eq!(Date::new(10_000, 1, 1), None);
    }

    #[test]
    fn earlier_dates_are_smaller() {
        let dates = ["1989-12-31", "1990-01-01", "1990-01-02", "1990-02-01"];
        assert!(dates.map(|text| text.parse::<Date>().unwrap()).is_sorted());
        let date = Date::new(1990, 4, 12).unwrap();
        assert_eq!((date.year(), date.month(), date.day()), (1990, 4, 12));
    }
}
