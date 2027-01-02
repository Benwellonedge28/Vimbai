//! When something about a place is true.

use std::fmt;

use vimbai_common::temporal::CivilDate;

use crate::JurisdictionError;

/// From a first day, included, to an end, not included. Either end may be open: a place whose beginning is not recorded, or one that
/// still exists. The day a country is renamed is the end of the old name and the first day of the new one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EffectivePeriod {
    from: Option<CivilDate>,
    until: Option<CivilDate>,
}

impl EffectivePeriod {
    /// Always, as far as this register says.
    pub const ALWAYS: Self = Self {
        from: None,
        until: None,
    };

    pub fn new(
        from: Option<CivilDate>,
        until: Option<CivilDate>,
    ) -> Result<Self, JurisdictionError> {
        match (from, until) {
            (Some(from), Some(until)) if from >= until => Err(JurisdictionError::Definition(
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

    /// Whether the period lies wholly before a day.
    pub fn ended_by(self, day: CivilDate) -> bool {
        self.until.is_some_and(|until| until <= day)
    }

    /// The days on which something changes: every first day and every end that is written down.
    pub fn edges(self) -> impl Iterator<Item = CivilDate> {
        self.from.into_iter().chain(self.until)
    }
}

impl fmt::Display for EffectivePeriod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let end = |day: Option<CivilDate>| day.map_or_else(String::new, |day| day.to_string());
        write!(f, "{}/{}", end(self.from), end(self.until))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    fn period(from: &str, until: &str) -> EffectivePeriod {
        let end = |text: &str| (!text.is_empty()).then(|| day(text));
        EffectivePeriod::new(end(from), end(until)).expect("a period")
    }

    #[test]
    fn the_first_day_counts_and_the_end_does_not() {
        let rhodesia = period("", "1980-04-18");
        let zimbabwe = period("1980-04-18", "");
        assert!(rhodesia.includes(day("1980-04-17")));
        assert!(!rhodesia.includes(day("1980-04-18")));
        assert!(zimbabwe.includes(day("1980-04-18")));
        assert!(
            !rhodesia.overlaps(zimbabwe),
            "a change of name is not two names on one day"
        );
        assert!(period("2000-01-01", "2001-01-01").overlaps(period("2000-12-31", "")));
        assert!(EffectivePeriod::ALWAYS.overlaps(rhodesia));
        assert!(EffectivePeriod::new(Some(day("2001-01-01")), Some(day("2001-01-01"))).is_err());
        assert_eq!(zimbabwe.to_string(), "1980-04-18/");
    }
}
