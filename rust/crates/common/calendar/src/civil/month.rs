//! One month of one year, written `2026-07`.

use std::fmt;

use vimbai_common::temporal::{days_in_month, CivilDate, DatePeriod};

use crate::CalendarError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Month {
    first: CivilDate,
}

impl Month {
    pub fn new(year: u16, month: u8) -> Result<Self, CalendarError> {
        let first = CivilDate::new(year, month, 1)?;
        Ok(Self { first })
    }

    /// The month a day is in.
    pub fn of(day: CivilDate) -> Result<Self, CalendarError> {
        Self::new(day.year(), day.month())
    }

    /// Reads `2026-07` and nothing else.
    pub fn read(text: &str) -> Result<Self, CalendarError> {
        let wrong = || CalendarError::Unreadable(text.to_owned());
        let digits = |part: &str| part.bytes().all(|one| one.is_ascii_digit());
        match text.split_once('-') {
            Some((year, month))
                if year.len() == 4 && month.len() == 2 && digits(year) && digits(month) =>
            {
                let year = year.parse().map_err(|_| wrong())?;
                Self::new(year, month.parse().map_err(|_| wrong())?).map_err(|_| wrong())
            }
            _ => Err(wrong()),
        }
    }

    pub fn year(self) -> u16 {
        self.first.year()
    }

    /// 1 to 12.
    pub fn number(self) -> u8 {
        self.first.month()
    }

    pub fn first(self) -> CivilDate {
        self.first
    }

    pub fn last(self) -> Result<CivilDate, CalendarError> {
        let days = days_in_month(self.year(), self.number())?;
        Ok(CivilDate::new(self.year(), self.number(), days)?)
    }

    pub fn days(self) -> Result<DatePeriod, CalendarError> {
        Ok(DatePeriod::new(self.first, self.last()?)?)
    }

    /// So many months later, or earlier when negative.
    pub fn plus(self, months: i64) -> Result<Self, CalendarError> {
        let outside = CalendarError::Time(vimbai_common::errors::TemporalError::OutOfRange);
        let place = self.place().checked_add(months);
        let place = place.ok_or_else(|| outside.clone())?;
        let year = u16::try_from(place.div_euclid(12)).map_err(|_| outside.clone())?;
        let month = u8::try_from(place.rem_euclid(12) + 1).map_err(|_| outside)?;
        Self::new(year, month)
    }

    /// Months from this one to `later`, negative when `later` comes first.
    pub fn until(self, later: Self) -> i64 {
        later.place() - self.place()
    }

    fn place(self) -> i64 {
        i64::from(self.year()) * 12 + i64::from(self.number()) - 1
    }
}

/// Every month that has a day in the period, the first one first.
pub fn months_of(days: DatePeriod) -> Result<Vec<Month>, CalendarError> {
    let first = Month::of(days.first())?;
    let count = first.until(Month::of(days.last())?);
    (0..=count).map(|later| first.plus(later)).collect()
}

impl fmt::Display for Month {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.year(), self.number())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    #[test]
    fn months_are_read_counted_and_written() {
        let july = Month::read("2026-07").expect("a month");
        assert_eq!(july.to_string(), "2026-07");
        for (later, name) in [
            (0, "2026-07"),
            (6, "2027-01"),
            (-7, "2025-12"),
            (24, "2028-07"),
        ] {
            let other = july.plus(later).expect("a month");
            assert_eq!(other.to_string(), name);
            assert_eq!(july.until(other), later);
        }
        for wrong in [
            "2026",
            "2026-7",
            "2026-13",
            "2026-00",
            "26-07",
            "2026-07-01",
            "+026-07",
            "",
        ] {
            assert!(Month::read(wrong).is_err(), "{wrong}");
        }
        assert!(july.plus(i64::MAX).is_err());
        assert!(july.plus(100_000).is_err());
    }

    #[test]
    fn a_month_ends_on_its_own_last_day() {
        for (month, last) in [
            ("2028-02", "2028-02-29"),
            ("2100-02", "2100-02-28"),
            ("2026-12", "2026-12-31"),
        ] {
            let month = Month::read(month).expect("a month");
            assert_eq!(month.last(), Ok(day(last)));
        }
    }
}
