//! When it happened: on a day, or at an instant.

use vimbai_common::temporal::CivilDate;

/// A day is a day where it happened. It is not an instant, and nothing here turns one into the other: that needs a place's clock,
/// which the Calendar crate owns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OccurrenceTime {
    OnDay(CivilDate),
    /// An instant written as the producer wrote it, such as 2027-01-31T14:05:00Z, with the day it fell on where it happened.
    At {
        instant: String,
        local_day: CivilDate,
    },
}

impl OccurrenceTime {
    pub fn day(&self) -> CivilDate {
        match self {
            Self::OnDay(day) | Self::At { local_day: day, .. } => *day,
        }
    }

    /// The instant, only when one was given.
    pub fn instant(&self) -> Option<&str> {
        match self {
            Self::OnDay(_) => None,
            Self::At { instant, .. } => Some(instant),
        }
    }
}
