//! A day on the calendar.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::read_date;
use crate::errors::{CommonError, TemporalError};

/// A day from 0001-01-01 to 9999-12-31, with no time and no place. Which moment it begins depends on where one is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct CivilDate {
    year: u16,
    month: u8,
    day: u8,
}

impl CivilDate {
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self, TemporalError> {
        if !(1..=9999).contains(&year) {
            return Err(TemporalError::OutOfRange);
        }
        if day == 0 || day > days_in_month(year, month)? {
            return Err(TemporalError::InvalidDate);
        }
        Ok(CivilDate { year, month, day })
    }

    pub fn year(self) -> u16 {
        self.year
    }

    pub fn month(self) -> u8 {
        self.month
    }

    pub fn day(self) -> u8 {
        self.day
    }

    /// Days since 1970-01-01, negative before it.
    pub fn day_number(self) -> i64 {
        day_number(self.year.into(), self.month.into(), self.day.into())
    }

    pub fn from_day_number(number: i64) -> Result<Self, TemporalError> {
        let first = day_number(1, 1, 1);
        let last = day_number(9999, 12, 31);
        if !(first..=last).contains(&number) {
            return Err(TemporalError::OutOfRange);
        }
        let (year, month, day) = date_on_day(number);
        let part = |_| TemporalError::OutOfRange;
        CivilDate::new(
            u16::try_from(year).map_err(part)?,
            u8::try_from(month).map_err(part)?,
            u8::try_from(day).map_err(part)?,
        )
    }

    /// So many days later, or earlier when negative.
    pub fn plus_days(self, days: i64) -> Result<Self, TemporalError> {
        let number = self.day_number().checked_add(days);
        Self::from_day_number(number.ok_or(TemporalError::OutOfRange)?)
    }

    /// Days from this date to `later`, negative when `later` comes first.
    pub fn days_until(self, later: Self) -> i64 {
        later.day_number() - self.day_number()
    }
}

/// 28 to 31. No such month is an error.
pub fn days_in_month(year: u16, month: u8) -> Result<u8, TemporalError> {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        2 if leap => Ok(29),
        2 => Ok(28),
        4 | 6 | 9 | 11 => Ok(30),
        1..=12 => Ok(31),
        _ => Err(TemporalError::InvalidDate),
    }
}

/// Days from 1970-01-01 to a date, in closed form.
pub(crate) fn day_number(year: i64, month: i64, day: i64) -> i64 {
    // the year is taken to begin in March, so that a leap day comes last
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month_from_march = (month + 9) % 12;
    let day_of_year = (153 * month_from_march + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The year, month and day so many days from 1970-01-01.
pub(crate) fn date_on_day(number: i64) -> (i64, i64, i64) {
    let shifted = number + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = (month_from_march + 2) % 12 + 1;
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

impl fmt::Display for CivilDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl From<CivilDate> for String {
    fn from(date: CivilDate) -> Self {
        date.to_string()
    }
}

impl TryFrom<String> for CivilDate {
    type Error = CommonError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        read_date(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: u16, month: u8, day: u8) -> CivilDate {
        CivilDate::new(year, month, day).expect("a date")
    }

    #[test]
    fn a_day_that_is_not_on_the_calendar_is_refused() {
        for (year, month, day) in [(2024, 2, 29), (2000, 2, 29), (9999, 12, 31), (1, 1, 1)] {
            assert!(CivilDate::new(year, month, day).is_ok());
        }
        for (year, month, day) in [
            (2026, 2, 31),
            (2026, 2, 29),
            (1900, 2, 29),
            (2026, 4, 31),
            (2026, 13, 1),
            (2026, 0, 1),
            (2026, 1, 0),
        ] {
            assert_eq!(
                CivilDate::new(year, month, day),
                Err(TemporalError::InvalidDate)
            );
        }
        assert_eq!(CivilDate::new(0, 1, 1), Err(TemporalError::OutOfRange));
    }

    #[test]
    fn walking_eight_hundred_years_day_by_day_agrees_with_the_count() {
        let (mut year, mut month, mut day) = (1600, 1, 1);
        let start = date(year, month, day).day_number();
        for number in start..start + 2 * 146_097 {
            let today = date(year, month, day);
            assert_eq!(today.day_number(), number);
            assert_eq!(CivilDate::from_day_number(number), Ok(today));
            day += 1;
            if day > days_in_month(year, month).expect("a month") {
                (month, day) = (month + 1, 1);
            }
            if month > 12 {
                (year, month) = (year + 1, 1);
            }
        }
        assert_eq!((year, month, day), (2400, 1, 1));
        assert_eq!(date(1970, 1, 1).day_number(), 0);
    }

    #[test]
    fn counting_days_stops_at_the_ends_of_the_calendar() {
        assert_eq!(date(2026, 1, 31).plus_days(30), Ok(date(2026, 3, 2)));
        assert_eq!(date(2024, 3, 1).plus_days(-1), Ok(date(2024, 2, 29)));
        assert_eq!(date(2026, 2, 1).days_until(date(2026, 1, 1)), -31);
        for (from, days) in [
            (date(9999, 12, 31), 1),
            (date(1, 1, 1), -1),
            (date(2026, 1, 1), i64::MAX),
            (date(2026, 1, 1), i64::MIN),
        ] {
            assert_eq!(from.plus_days(days), Err(TemporalError::OutOfRange));
        }
    }

    #[test]
    fn a_date_in_a_file_is_checked() {
        let text = "\"2026-02-28\"";
        let read: CivilDate = serde_json::from_str(text).expect("a date");
        assert_eq!(serde_json::to_string(&read).expect("written"), text);
        assert!(serde_json::from_str::<CivilDate>("\"2026-02-31\"").is_err());
    }
}
