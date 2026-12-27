//! Finding, adding and counting working days. The same for one business and for several together.

use vimbai_common::temporal::{CivilDate, DatePeriod};

use crate::CalendarError;

/// Nobody closes for longer, so a search that finds nothing by then has a calendar that is wrong.
const A_YEAR: usize = 366;

/// About a hundred and fifty years of one working day a week.
const MOST: i64 = 8_000;

pub trait WorkingDays {
    fn is_working(&self, day: CivilDate) -> Result<bool, CalendarError>;

    /// The day itself when it is a working day, or the first one after it.
    fn on_or_after(&self, day: CivilDate) -> Result<CivilDate, CalendarError> {
        self.search(day, 1)
    }

    /// The day itself when it is a working day, or the last one before it.
    fn on_or_before(&self, day: CivilDate) -> Result<CivilDate, CalendarError> {
        self.search(day, -1)
    }

    /// The day itself is not looked at when `step` starts one further.
    fn search(&self, from: CivilDate, step: i64) -> Result<CivilDate, CalendarError> {
        let mut day = from;
        for _ in 0..A_YEAR {
            if self.is_working(day)? {
                return Ok(day);
            }
            day = day.plus_days(step)?;
        }
        Err(CalendarError::NoWorkingDay(from))
    }

    /// So many working days later, or earlier when the count is below nothing. The day itself is not counted.
    ///
    /// None after a day that is not a working day is the next working day.
    fn plus_working_days(&self, day: CivilDate, count: i64) -> Result<CivilDate, CalendarError> {
        if count == 0 {
            return self.on_or_after(day);
        }
        if count.abs() > MOST {
            return Err(CalendarError::Definition(
                "at most 8000 working days can be added at once",
            ));
        }
        let step = count.signum();
        let mut found = day;
        for _ in 0..count.abs() {
            found = self.search(found.plus_days(step)?, step)?;
        }
        Ok(found)
    }

    /// How many days of these are working days. Both ends are looked at.
    fn working_days_in(&self, days: DatePeriod) -> Result<i64, CalendarError> {
        let mut count = 0;
        for later in 0..days.days() {
            count += i64::from(self.is_working(days.first().plus_days(later)?)?);
        }
        Ok(count)
    }
}
