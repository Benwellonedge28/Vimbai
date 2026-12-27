//! Twelve months that need not start in January.

use vimbai_common::temporal::{CivilDate, DatePeriod};

use crate::civil::Month;
use crate::CalendarError;

/// Starts on the same day every year, such as 1 July or 6 April.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonthYear {
    month: u8,
    day: u8,
}

impl MonthYear {
    pub const JANUARY: Self = Self { month: 1, day: 1 };

    /// A year cannot start after the 28th, because some months end then.
    pub fn starting(month: u8, day: u8) -> Result<Self, CalendarError> {
        if !(1..=12).contains(&month) {
            return Err(CalendarError::Definition(
                "the month has to be from 1 to 12",
            ));
        }
        if !(1..=28).contains(&day) {
            return Err(CalendarError::Definition(
                "a financial year has to start on a day every month has, from the 1st to the 28th",
            ));
        }
        Ok(Self { month, day })
    }

    pub fn month(self) -> u8 {
        self.month
    }

    pub fn day(self) -> u8 {
        self.day
    }

    /// The year that ends in `number`.
    pub(crate) fn year(self, number: u16) -> Result<DatePeriod, CalendarError> {
        if self == Self::JANUARY {
            let last = CivilDate::new(number, 12, 31)?;
            return Ok(DatePeriod::new(CivilDate::new(number, 1, 1)?, last)?);
        }
        let next = CivilDate::new(number, self.month, self.day)?;
        let first = CivilDate::new(number.saturating_sub(1), self.month, self.day)?;
        Ok(DatePeriod::new(first, next.plus_days(-1)?)?)
    }

    fn next_start(self, first: CivilDate) -> Result<CivilDate, CalendarError> {
        let month = Month::of(first)?;
        let month = if first.day() < self.day {
            month
        } else {
            month.plus(1)?
        };
        Ok(CivilDate::new(month.year(), month.number(), self.day)?)
    }

    /// A period runs from the start day of one month to the day before it in the next.
    pub(crate) fn periods(self, days: DatePeriod) -> Result<Vec<DatePeriod>, CalendarError> {
        let mut periods = Vec::new();
        let mut first = days.first();
        while first <= days.last() {
            // December 9999 has no month after it, and its period ends with the year
            let last = match self.next_start(first) {
                Ok(next) => next.plus_days(-1)?.min(days.last()),
                Err(_) => days.last(),
            };
            periods.push(DatePeriod::new(first, last)?);
            if last == days.last() {
                break;
            }
            first = last.plus_days(1)?;
        }
        Ok(periods)
    }
}
