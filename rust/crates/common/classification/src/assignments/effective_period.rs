//! The days something holds.

use std::fmt;

use vimbai_common::temporal::CivilDate;

use crate::ClassificationError;

/// From a first day, included, to an end, not included. Either end may be open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Period {
    from: Option<CivilDate>,
    until: Option<CivilDate>,
}

impl Period {
    pub const ALWAYS: Self = Self {
        from: None,
        until: None,
    };

    pub fn new(
        from: Option<CivilDate>,
        until: Option<CivilDate>,
    ) -> Result<Self, ClassificationError> {
        match (from, until) {
            (Some(from), Some(until)) if from >= until => Err(ClassificationError::Definition(
                format!("a period that starts on {from} has to end after it, not on {until}"),
            )),
            _ => Ok(Self { from, until }),
        }
    }

    pub fn from(self) -> Option<CivilDate> {
        self.from
    }

    pub fn until(self) -> Option<CivilDate> {
        self.until
    }

    pub fn includes(self, day: CivilDate) -> bool {
        self.from.is_none_or(|from| from <= day) && self.until.is_none_or(|until| day < until)
    }

    pub fn overlaps(self, other: Self) -> bool {
        let before = |end: Option<CivilDate>, start: Option<CivilDate>| matches!((end, start), (Some(end), Some(start)) if end <= start);
        !before(self.until, other.from) && !before(other.until, self.from)
    }
}

impl fmt::Display for Period {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let end = |day: Option<CivilDate>| day.map_or_else(String::new, |day| day.to_string());
        write!(f, "{}/{}", end(self.from), end(self.until))
    }
}
