//! The third Wednesday of March, June, September and December, on which many futures end.

use vimbai_common::temporal::CivilDate;

use crate::civil::Weekday;
use crate::holidays::rules::{WeekdayOccurrence, Which};
use crate::CalendarError;

/// The first such day after this one.
pub fn next_imm_day(after: CivilDate) -> Result<CivilDate, CalendarError> {
    let mut year = after.year();
    loop {
        for month in [3, 6, 9, 12] {
            let day =
                WeekdayOccurrence::new(month, Weekday::Wednesday, Which::Third, 0)?.day_in(year)?;
            if day > after {
                return Ok(day);
            }
        }
        year += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    #[test]
    fn the_next_one_is_after_the_day_that_was_given() {
        for (after, next) in [
            ("2026-12-27", "2027-03-17"),
            ("2027-03-16", "2027-03-17"),
            ("2027-03-17", "2027-06-16"),
            ("2027-12-15", "2028-03-15"),
        ] {
            assert_eq!(next_imm_day(day(after)), Ok(day(next)));
        }
        assert!(next_imm_day(day("9999-12-31")).is_err());
    }
}
