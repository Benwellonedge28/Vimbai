//! A holiday that comes back, or a single day.

use vimbai_common::temporal::CivilDate;

use super::rules::{Easter, FixedDate, WeekdayOccurrence};
use super::Moved;
use crate::CalendarError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// The same date every year.
    EachYear(FixedDate),
    /// Such as the second Monday of August.
    Weekday(WeekdayOccurrence),
    /// So many days from Easter.
    Easter(Easter),
    /// One day only. A holiday that follows the moon is entered this way, once its day is announced.
    Once(CivilDate),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HolidayDefinition {
    pub name: String,
    pub rule: Rule,
    pub moved: Moved,
    pub first_year: Option<u16>,
    pub last_year: Option<u16>,
}

impl HolidayDefinition {
    /// The holiday's own day in a year, before anything is moved. Nothing when there is none that year.
    pub fn day_in(&self, year: u16) -> Result<Option<CivilDate>, CalendarError> {
        let outside = self.first_year.is_some_and(|first| year < first)
            || self.last_year.is_some_and(|last| year > last);
        if outside {
            return Ok(None);
        }
        match self.rule {
            Rule::EachYear(rule) => rule.day_in(year),
            Rule::Weekday(rule) => rule.day_in(year).map(Some),
            Rule::Easter(rule) => rule.day_in(year),
            Rule::Once(day) => Ok((day.year() == year).then_some(day)),
        }
    }
}
