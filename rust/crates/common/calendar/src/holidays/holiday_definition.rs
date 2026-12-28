//! A holiday that comes back, or a single day.

use vimbai_common::temporal::CivilDate;

use super::rules::{CalendarDay, Easter, FixedDate, WeekdayOccurrence};
use super::Moved;
use crate::CalendarError;

/// How many days an announced day can be from the expected one. More than that and it is another year's.
const NEAR: i64 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// The same date every year.
    EachYear(FixedDate),
    /// Such as the second Monday of August.
    Weekday(WeekdayOccurrence),
    /// So many days from Easter.
    Easter(Easter),
    /// A day of another calendar.
    OtherCalendar(CalendarDay),
    /// One day only.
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
    /// The holiday's own days in a year, before anything is moved. Most have one, and some years have none.
    pub fn days_in(&self, year: u16) -> Result<Vec<CivilDate>, CalendarError> {
        let outside = self.first_year.is_some_and(|first| year < first)
            || self.last_year.is_some_and(|last| year > last);
        if outside {
            return Ok(Vec::new());
        }
        let day = match self.rule {
            Rule::EachYear(rule) => rule.day_in(year)?,
            Rule::Weekday(rule) => Some(rule.day_in(year)?),
            Rule::Easter(rule) => rule.day_in(year)?,
            Rule::OtherCalendar(rule) => return rule.days_in(year),
            Rule::Once(day) => (day.year() == year).then_some(day),
        };
        Ok(day.into_iter().collect())
    }

    /// Whether the day can still turn out to be another one, because the moon has to be seen first.
    pub fn can_differ(&self) -> bool {
        matches!(self.rule, Rule::OtherCalendar(rule) if rule.system().certainty().can_differ())
    }

    /// Whether this one says on which day the other was kept in the end: a single day, under the same name, close to it.
    pub(crate) fn settles(&self, other: &Self, expected: CivilDate) -> bool {
        let Rule::Once(day) = self.rule else {
            return false;
        };
        let name = |one: &Self| one.name.trim().to_lowercase();
        other.can_differ() && name(self) == name(other) && day.days_until(expected).abs() <= NEAR
    }
}
