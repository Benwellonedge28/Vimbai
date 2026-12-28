//! A weekday of a month, such as the second Monday of August, or the day after it.

use vimbai_common::temporal::CivilDate;

use crate::civil::{Month, Weekday};
use crate::CalendarError;

/// There is no fifth: some months do not have one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    First,
    Second,
    Third,
    Fourth,
    Last,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeekdayOccurrence {
    month: u8,
    weekday: Weekday,
    which: Which,
    days_after: i8,
}

impl WeekdayOccurrence {
    /// With `days_after` the holiday is so many days after that weekday, or before it when it is below nothing.
    pub fn new(
        month: u8,
        weekday: Weekday,
        which: Which,
        days_after: i8,
    ) -> Result<Self, CalendarError> {
        Month::new(2000, month)?;
        if !(-31..=31).contains(&days_after) {
            return Err(CalendarError::Definition(
                "a holiday is at most 31 days from the weekday it follows",
            ));
        }
        Ok(Self {
            month,
            weekday,
            which,
            days_after,
        })
    }

    pub fn day_in(self, year: u16) -> Result<CivilDate, CalendarError> {
        let month = Month::new(year, self.month)?;
        let weeks = match self.which {
            Which::First => 0,
            Which::Second => 1,
            Which::Third => 2,
            Which::Fourth => 3,
            Which::Last => {
                let last = month.last()?;
                let back = self.weekday.days_to(Weekday::of(last));
                return Ok(last.plus_days(i64::from(self.days_after) - back)?);
            }
        };
        let first = month.first();
        let to_go = Weekday::of(first).days_to(self.weekday);
        Ok(first.plus_days(to_go + 7 * weeks + i64::from(self.days_after))?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    #[test]
    fn a_weekday_of_a_month_is_found_and_the_day_after_it() {
        let on = |month, weekday, which, after, year| {
            WeekdayOccurrence::new(month, weekday, which, after).and_then(|rule| rule.day_in(year))
        };
        use Weekday::{Monday, Thursday};
        assert_eq!(on(8, Monday, Which::Second, 0, 2026), Ok(day("2026-08-10")));
        assert_eq!(on(8, Monday, Which::Second, 1, 2026), Ok(day("2026-08-11")));
        assert_eq!(on(6, Monday, Which::First, 0, 2026), Ok(day("2026-06-01")));
        assert_eq!(on(5, Monday, Which::Last, 0, 2026), Ok(day("2026-05-25")));
        assert_eq!(on(8, Monday, Which::Last, 0, 2026), Ok(day("2026-08-31")));
        assert_eq!(
            on(11, Thursday, Which::Fourth, 0, 2026),
            Ok(day("2026-11-26"))
        );
        assert_eq!(on(1, Monday, Which::Third, 0, 2027), Ok(day("2027-01-18")));
        assert!(on(8, Monday, Which::Second, 32, 2026).is_err());
        assert!(on(0, Monday, Which::First, 0, 2026).is_err());
    }
}
