//! Gathers every namespace's rules into the ruleset for a year.

use std::ops::RangeInclusive;

use crate::engine::{Module, Ruleset};
use crate::facts;
use crate::ny;
use crate::us;

/// The years we have rules for.
pub const YEARS: RangeInclusive<u16> = 2023..=2025;

/// Every namespace's facts and rules. Each arrives with its own task.
pub const MODULES: &[Module] = &[facts::MODULE, us::MODULE, ny::MODULE];

/// The rules for a year, or why there are none.
pub fn for_year(year: u16) -> Result<Ruleset, String> {
    if !YEARS.contains(&year) {
        let (first, last) = (YEARS.start(), YEARS.end());
        return Err(format!("henry-tax covers {first} to {last}, not {year}"));
    }
    Ruleset::new(year, MODULES, &[]).map_err(|problems| {
        let problems: Vec<_> = problems.iter().map(ToString::to_string).collect();
        format!(
            "henry-tax's own rules don't fit together: {}",
            problems.join("; ")
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_year_fits_together() {
        for year in YEARS {
            assert_eq!(for_year(year).unwrap().year(), year);
        }
        assert_eq!(
            for_year(2022).unwrap_err(),
            "henry-tax covers 2023 to 2025, not 2022"
        );
        assert!(for_year(2026).is_err());
    }
}
