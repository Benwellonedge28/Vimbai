//! What can go wrong with a calendar.

use std::fmt;

use vimbai_common::errors::TemporalError;
use vimbai_common::temporal::CivilDate;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CalendarError {
    /// The day does not exist or is outside the years 1 to 9999.
    Time(TemporalError),
    /// A rule that cannot make years, with what is wrong with it.
    Definition(&'static str),
    /// Words that name no period.
    Unreadable(String),
    /// Words that name more than one period, with a name for each that is clear.
    Ambiguous { said: String, meant: Vec<String> },
    /// No working day within a year of this one.
    NoWorkingDay(CivilDate),
}

impl CalendarError {
    /// A word for programs. It never changes.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Time(_) => "calendar.time",
            Self::Definition(_) => "calendar.definition",
            Self::Unreadable(_) => "calendar.unreadable",
            Self::Ambiguous { .. } => "calendar.ambiguous",
            Self::NoWorkingDay(_) => "calendar.no_working_day",
        }
    }
}

impl fmt::Display for CalendarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Time(error) => write!(f, "{error}"),
            Self::Definition(what) => f.write_str(what),
            Self::Unreadable(said) => write!(f, "{said} is not a period of this calendar"),
            Self::Ambiguous { said, meant } => {
                write!(f, "{said} can mean {}", meant.join(" or "))
            }
            Self::NoWorkingDay(day) => {
                write!(f, "there is no working day within a year of {day}")
            }
        }
    }
}

impl std::error::Error for CalendarError {}

impl From<TemporalError> for CalendarError {
    fn from(error: TemporalError) -> Self {
        Self::Time(error)
    }
}
