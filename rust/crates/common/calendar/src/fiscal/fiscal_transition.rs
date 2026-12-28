//! Changing when the financial year starts.

use vimbai_common::temporal::CivilDate;

use super::Pattern;

/// What becomes of the days between the last full year and the first new one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DaysBetween {
    /// They are a short year of their own.
    ShortYear,
    /// They belong to the year before, which is longer than twelve months.
    JoinYearBefore,
}

/// From `from` the years follow another rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Transition {
    pub from: CivilDate,
    pub pattern: Pattern,
    pub between: DaysBetween,
}
