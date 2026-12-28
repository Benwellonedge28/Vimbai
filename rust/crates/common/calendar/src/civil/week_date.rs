//! Weeks as ISO 8601 numbers them: from Monday, and the first week of a year is the one with its first Thursday.

use std::fmt;

use vimbai_common::temporal::CivilDate;

use super::Weekday;
use crate::CalendarError;

/// Written `2026-W53-7`. The year is the year of the week, which near New Year may not be the year of the day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeekDate {
    pub year: u16,
    pub week: u8,
    pub weekday: Weekday,
}

impl WeekDate {
    pub fn of(day: CivilDate) -> Result<Self, CalendarError> {
        let weekday = Weekday::of(day);
        let thursday = day.plus_days(4 - i64::from(weekday.number()))?;
        let new_year = CivilDate::new(thursday.year(), 1, 1)?;
        let week = new_year.days_until(thursday) / 7 + 1;
        Ok(Self {
            year: thursday.year(),
            week: u8::try_from(week).unwrap_or(u8::MAX),
            weekday,
        })
    }

    pub fn day(self) -> Result<CivilDate, CalendarError> {
        // the fourth of January is always in the first week
        let fourth = CivilDate::new(self.year, 1, 4)?;
        let monday = i64::from(self.week) * 7 - 6 - i64::from(Weekday::of(fourth).number());
        let day = fourth.plus_days(monday + i64::from(self.weekday.number()) - 1)?;
        if Self::of(day)? != self {
            return Err(CalendarError::Unreadable(self.to_string()));
        }
        Ok(day)
    }
}

impl fmt::Display for WeekDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-W{:02}-{}",
            self.year,
            self.week,
            self.weekday.number()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    #[test]
    fn weeks_near_new_year_belong_to_the_year_of_their_thursday() {
        for (date, week) in [
            ("2026-01-01", "2026-W01-4"),
            ("2027-01-01", "2026-W53-5"),
            ("2027-01-04", "2027-W01-1"),
            ("2024-12-30", "2025-W01-1"),
            ("2023-01-01", "2022-W52-7"),
        ] {
            assert_eq!(WeekDate::of(day(date)).expect("a week").to_string(), week);
        }
    }

    #[test]
    fn every_day_goes_to_its_week_and_back() {
        let first = day("1999-12-20");
        for later in 0..3_000 {
            let date = first.plus_days(later).expect("a date");
            assert_eq!(WeekDate::of(date).and_then(WeekDate::day), Ok(date));
        }
        let none = WeekDate {
            year: 2025,
            week: 53,
            weekday: Weekday::Monday,
        };
        assert!(none.day().is_err());
    }
}
