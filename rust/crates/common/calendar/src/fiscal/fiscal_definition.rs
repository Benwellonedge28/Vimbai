//! The rule that says when each financial year starts.

use vimbai_common::temporal::{CivilDate, DatePeriod};

use super::patterns::{MonthYear, WeekYear};
use crate::CalendarError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    /// Twelve months from the same day every year.
    Months(MonthYear),
    /// 52 or 53 whole weeks.
    Weeks(WeekYear),
}

impl Pattern {
    /// January to December.
    pub const CALENDAR: Self = Self::Months(MonthYear::JANUARY);

    /// The days of the year called after this number: the year it ends in, or for weeks the year of the month it ends with.
    pub(crate) fn year(self, number: u16) -> Result<DatePeriod, CalendarError> {
        match self {
            Self::Months(rule) => rule.year(number),
            Self::Weeks(rule) => rule.year(number),
        }
    }

    /// The year a day is in, and its number.
    pub(crate) fn year_on(self, day: CivilDate) -> Result<(u16, DatePeriod), CalendarError> {
        // a year is called after the year of the day, the one before or the one after
        for number in [
            day.year(),
            day.year().saturating_add(1),
            day.year().saturating_sub(1),
        ] {
            match self.year(number) {
                Ok(days) if days.contains(day) => return Ok((number, days)),
                _ => {}
            }
        }
        Err(vimbai_common::errors::TemporalError::OutOfRange.into())
    }

    /// The periods inside a year, or inside the part of it that is left when the rule changed.
    pub(crate) fn periods(self, days: DatePeriod) -> Result<Vec<DatePeriod>, CalendarError> {
        match self {
            Self::Months(rule) => rule.periods(days),
            Self::Weeks(rule) => rule.periods(days),
        }
    }
}
