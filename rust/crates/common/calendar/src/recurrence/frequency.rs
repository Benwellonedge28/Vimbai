//! How often something comes back.

use std::num::NonZeroU16;

use vimbai_common::temporal::CivilDate;

use crate::arithmetic::{plus_months, MonthEnd};
use crate::business_days::WorkingWeek;
use crate::civil::{Month, Weekday};
use crate::holidays::rules::{WeekdayOccurrence, Which};
use crate::CalendarError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Every {
    Days(NonZeroU16),
    /// Every so many weeks, on each of these days.
    Weeks(NonZeroU16, WorkingWeek),
    /// Every so many months on the day it began. A quarter is 3 and a year 12.
    Months(NonZeroU16, MonthEnd),
    /// Every so many months on such a weekday, such as the last Friday.
    WeekdayOfMonth(NonZeroU16, Which, Weekday),
}

impl Every {
    /// So many times after the first. It is counted from the first and never from the one before, so the 31st comes back after a February.
    pub(super) fn nth(self, first: CivilDate, number: i64) -> Result<CivilDate, CalendarError> {
        match self {
            Self::Days(days) => Ok(first.plus_days(number * i64::from(days.get()))?),
            Self::Weeks(weeks, on) => {
                let days = on.days();
                let own = Weekday::of(first);
                let before = days.iter().filter(|one| one.number() < own.number());
                let count = i64::try_from(days.len()).unwrap_or(7);
                let place = number + i64::try_from(before.count()).unwrap_or(0);
                let weekday = usize::try_from(place % count)
                    .ok()
                    .and_then(|place| days.get(place))
                    .copied()
                    .unwrap_or(own);
                let week = place / count * i64::from(weeks.get()) * 7;
                let within = i64::from(weekday.number()) - i64::from(own.number());
                Ok(first.plus_days(week + within)?)
            }
            Self::Months(months, month_end) => {
                plus_months(first, number * i64::from(months.get()), month_end)
            }
            Self::WeekdayOfMonth(months, which, weekday) => {
                let month = Month::of(first)?.plus(number * i64::from(months.get()))?;
                WeekdayOccurrence::new(month.number(), weekday, which, 0)?.day_in(month.year())
            }
        }
    }
}
