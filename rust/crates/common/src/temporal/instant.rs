//! A moment, the same one everywhere on Earth.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::{read_moment, CivilDate, Duration};
use crate::errors::{CommonError, ConversionError, RepresentationError, TemporalError};

const SECOND: i128 = 1_000_000_000;
const MICROSECOND: i128 = 1_000;
pub(super) const DAY: i128 = 86_400 * SECOND;

/// Whole nanoseconds since 1970-01-01T00:00:00Z, within the years 1 to 9999. As in ordinary computer time, leap seconds are not
/// counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Instant(i128);

impl Instant {
    pub fn from_unix_nanoseconds(nanoseconds: i128) -> Result<Self, TemporalError> {
        let day = i64::try_from(nanoseconds.div_euclid(DAY));
        // a moment outside the calendar could not be written down
        CivilDate::from_day_number(day.map_err(|_| TemporalError::OutOfRange)?)?;
        Ok(Instant(nanoseconds))
    }

    pub fn from_unix_microseconds(microseconds: i64) -> Result<Self, TemporalError> {
        Self::from_unix_nanoseconds(i128::from(microseconds) * MICROSECOND)
    }

    pub fn from_unix_seconds(seconds: i64) -> Result<Self, TemporalError> {
        Self::from_unix_nanoseconds(i128::from(seconds) * SECOND)
    }

    pub fn unix_nanoseconds(self) -> i128 {
        self.0
    }

    /// Whole microseconds, as the database keeps them. An error when something would be lost.
    pub fn unix_microseconds(self) -> Result<i64, ConversionError> {
        if self.0 % MICROSECOND != 0 {
            return Err(ConversionError::Inexact);
        }
        i64::try_from(self.0 / MICROSECOND).map_err(|_| ConversionError::Unrepresentable)
    }

    pub fn plus(self, length: Duration) -> Result<Self, TemporalError> {
        let sum = self.0.checked_add(length.nanoseconds());
        Self::from_unix_nanoseconds(sum.ok_or(TemporalError::OutOfRange)?)
    }

    /// How long from `earlier` to this moment, negative when `earlier` is in fact later.
    pub fn since(self, earlier: Self) -> Duration {
        Duration::from_nanoseconds(self.0 - earlier.0)
    }
}

/// The one written form: `2026-01-31T08:30:00Z`, with a fraction of a second only when there is one.
impl fmt::Display for Instant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let day = i64::try_from(self.0.div_euclid(DAY)).map_err(|_| fmt::Error)?;
        let date = CivilDate::from_day_number(day).map_err(|_| fmt::Error)?;
        let of_day = self.0.rem_euclid(DAY);
        let (seconds, fraction) = (of_day / SECOND, of_day % SECOND);
        let (hour, minute, second) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
        write!(f, "{date}T{hour:02}:{minute:02}:{second:02}")?;
        if fraction != 0 {
            write!(f, ".{}", format!("{fraction:09}").trim_end_matches('0'))?;
        }
        f.write_str("Z")
    }
}

impl From<Instant> for String {
    fn from(instant: Instant) -> Self {
        instant.to_string()
    }
}

/// Accepts only the one written form. To read what other systems write, use [`read_moment`].
impl TryFrom<String> for Instant {
    type Error = CommonError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let instant = read_moment(&text)?.instant()?;
        if instant.to_string() == text {
            Ok(instant)
        } else {
            Err(RepresentationError::NonCanonical.into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moment_is_written_one_way_and_reads_back_exactly() {
        for (nanoseconds, text) in [
            (0, "1970-01-01T00:00:00Z"),
            (5_415 * SECOND, "1970-01-01T01:30:15Z"),
            (-1, "1969-12-31T23:59:59.999999999Z"),
            (DAY - SECOND / 10, "1970-01-01T23:59:59.9Z"),
        ] {
            let instant = Instant::from_unix_nanoseconds(nanoseconds).expect("in range");
            assert_eq!(instant.to_string(), text);
            let json = serde_json::to_string(&instant).expect("written");
            assert_eq!(
                serde_json::from_str::<Instant>(&json).expect("read"),
                instant
            );
        }
        for other in [
            "1970-01-01T02:00:00+02:00",
            "1970-01-01T00:00:00.0Z",
            "1970-01-01T00:00:00",
        ] {
            assert!(Instant::try_from(other.to_string()).is_err(), "{other}");
        }
    }

    #[test]
    fn nothing_smaller_than_the_unit_asked_for_is_dropped() {
        let fine = Instant::from_unix_nanoseconds(1_500).expect("in range");
        assert_eq!(fine.unix_microseconds(), Err(ConversionError::Inexact));
        let whole = Instant::from_unix_microseconds(-7).expect("in range");
        assert_eq!(whole.unix_microseconds(), Ok(-7));
    }

    #[test]
    fn a_moment_stays_on_the_calendar() {
        let last = Instant::try_from("9999-12-31T23:59:59.999999999Z".to_string()).expect("last");
        let least = Duration::from_nanoseconds(1);
        assert_eq!(last.plus(least), Err(TemporalError::OutOfRange));
        let before = last.plus(Duration::from_seconds(-60)).expect("in range");
        assert_eq!(last.since(before), Duration::from_seconds(60));
        assert!(Instant::from_unix_seconds(i64::MAX).is_err());
        assert!(Instant::from_unix_nanoseconds(i128::MIN).is_err());
    }
}
