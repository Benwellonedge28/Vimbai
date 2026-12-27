//! Twelve months that need not start in January.

use vimbai_common::temporal::{CivilDate, DatePeriod};

use crate::civil::Month;
use crate::CalendarError;

/// Starts on the same day every year, such as 1 July, 6 April or 31 October. In a month without that day it is the last day of the month.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonthYear {
    month: u8,
    day: u8,
}

impl MonthYear {
    pub const JANUARY: Self = Self { month: 1, day: 1 };

    /// Any day the month can have. 29 February is 28 February in a year without it.
    pub fn starting(month: u8, day: u8) -> Result<Self, CalendarError> {
        if !(1..=12).contains(&month) {
            return Err(CalendarError::Definition(
                "the month has to be from 1 to 12",
            ));
        }
        // 2000 was a leap year
        if day == 0 || day > Month::new(2000, month)?.last()?.day() {
            return Err(CalendarError::Definition("that month has no such day"));
        }
        Ok(Self { month, day })
    }

    pub fn month(self) -> u8 {
        self.month
    }

    pub fn day(self) -> u8 {
        self.day
    }

    /// The day a year or a period starts when it starts in this month.
    pub fn start_in(self, month: Month) -> Result<CivilDate, CalendarError> {
        let day = self.day.min(month.last()?.day());
        Ok(CivilDate::new(month.year(), month.number(), day)?)
    }

    /// The year that ends in `number`.
    pub(crate) fn year(self, number: u16) -> Result<DatePeriod, CalendarError> {
        if self == Self::JANUARY {
            let last = CivilDate::new(number, 12, 31)?;
            return Ok(DatePeriod::new(CivilDate::new(number, 1, 1)?, last)?);
        }
        let next = self.start_in(Month::new(number, self.month)?)?;
        let first = self.start_in(Month::new(number.saturating_sub(1), self.month)?)?;
        Ok(DatePeriod::new(first, next.plus_days(-1)?)?)
    }

    fn next_start(self, first: CivilDate) -> Result<CivilDate, CalendarError> {
        let month = Month::of(first)?;
        let start = self.start_in(month)?;
        if start > first {
            return Ok(start);
        }
        self.start_in(month.plus(1)?)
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
