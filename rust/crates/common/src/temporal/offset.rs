//! How far a local clock is from UTC.

use std::fmt;

use super::instant::DAY;
use super::{CivilDate, Instant};
use crate::errors::TemporalError;

/// Minutes ahead of UTC, negative when behind. It is not a time zone: `+01:00` does not say when a country changes its clocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UtcOffset(i16);

impl UtcOffset {
    pub const UTC: UtcOffset = UtcOffset(0);

    /// Less than a day either way.
    pub fn from_minutes(minutes: i16) -> Result<Self, TemporalError> {
        if minutes.unsigned_abs() < 24 * 60 {
            Ok(UtcOffset(minutes))
        } else {
            Err(TemporalError::InvalidOffset)
        }
    }

    pub fn minutes(self) -> i16 {
        self.0
    }
}

impl fmt::Display for UtcOffset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0 == 0 {
            return f.write_str("Z");
        }
        let sign = if self.0 < 0 { '-' } else { '+' };
        let minutes = self.0.unsigned_abs();
        write!(f, "{sign}{:02}:{:02}", minutes / 60, minutes % 60)
    }
}

/// A date and a time of day as a clock on the wall shows them. Without an offset it is not known which moment that was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LocalMoment {
    date: CivilDate,
    nanoseconds: i64,
}

impl LocalMoment {
    /// 23:59:59 is the last second of a day. 24:00 and a leap second are refused.
    pub fn new(
        date: CivilDate,
        (hour, minute, second): (u8, u8, u8),
        nanosecond: u32,
    ) -> Result<Self, TemporalError> {
        if hour > 23 || minute > 59 || second > 59 || nanosecond > 999_999_999 {
            return Err(TemporalError::InvalidTime);
        }
        let seconds = i64::from(hour) * 3600 + i64::from(minute) * 60 + i64::from(second);
        Ok(LocalMoment {
            date,
            nanoseconds: seconds * 1_000_000_000 + i64::from(nanosecond),
        })
    }

    pub fn date(self) -> CivilDate {
        self.date
    }

    /// The moment this was where the clocks were that far from UTC.
    pub fn at(self, offset: UtcOffset) -> Result<Instant, TemporalError> {
        let local = i128::from(self.date.day_number()) * DAY + i128::from(self.nanoseconds);
        Instant::from_unix_nanoseconds(local - i128::from(offset.0) * 60_000_000_000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_ahead_of_utc_reaches_the_same_clock_time_earlier() {
        let date = CivilDate::new(1970, 1, 1).expect("a date");
        let local = LocalMoment::new(date, (2, 0, 0), 0).expect("a time");
        let at = |minutes| {
            let offset = UtcOffset::from_minutes(minutes).expect("an offset");
            local.at(offset).expect("in range").to_string()
        };
        assert_eq!(at(120), "1970-01-01T00:00:00Z");
        assert_eq!(at(0), "1970-01-01T02:00:00Z");
        assert_eq!(at(-330), "1970-01-01T07:30:00Z");
        assert_eq!(at(180), "1969-12-31T23:00:00Z");
    }

    #[test]
    fn impossible_times_and_offsets_are_refused() {
        let date = CivilDate::new(2026, 12, 31).expect("a date");
        for time in [(24, 0, 0), (23, 60, 0), (23, 59, 60)] {
            assert_eq!(
                LocalMoment::new(date, time, 0),
                Err(TemporalError::InvalidTime)
            );
        }
        for minutes in [1440, -1440, i16::MIN] {
            assert_eq!(
                UtcOffset::from_minutes(minutes),
                Err(TemporalError::InvalidOffset)
            );
        }
        let behind = UtcOffset::from_minutes(-90).expect("an offset");
        assert_eq!(behind.to_string(), "-01:30");
    }
}
