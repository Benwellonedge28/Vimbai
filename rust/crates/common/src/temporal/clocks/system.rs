//! The clocks of this computer.

use std::time::{Instant as Started, SystemTime, UNIX_EPOCH};

use super::{SteadyClock, WallClock};
use crate::errors::TemporalError;
use crate::temporal::{Duration, Instant};

/// The date and time this computer is set to, which may be wrong. A clock set before 1970 counts as unavailable.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemWallClock;

impl WallClock for SystemWallClock {
    fn now(&self) -> Result<Instant, TemporalError> {
        moment(SystemTime::now())
    }
}

fn moment(time: SystemTime) -> Result<Instant, TemporalError> {
    let since = time.duration_since(UNIX_EPOCH);
    let since = since.map_err(|_| TemporalError::ClockUnavailable)?;
    let nanoseconds = i128::try_from(since.as_nanos()).map_err(|_| TemporalError::OutOfRange)?;
    Instant::from_unix_nanoseconds(nanoseconds)
}

/// Time since it was made.
#[derive(Clone, Copy, Debug)]
pub struct SystemSteadyClock(Started);

impl SystemSteadyClock {
    pub fn start() -> Self {
        SystemSteadyClock(Started::now())
    }
}

impl SteadyClock for SystemSteadyClock {
    fn elapsed(&self) -> Result<Duration, TemporalError> {
        let nanoseconds = i128::try_from(self.0.elapsed().as_nanos());
        let nanoseconds = nanoseconds.map_err(|_| TemporalError::OutOfRange)?;
        Ok(Duration::from_nanoseconds(nanoseconds))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clock_set_before_1970_is_unavailable_and_not_1970() {
        let second = std::time::Duration::from_secs(1);
        let before = UNIX_EPOCH - second;
        assert_eq!(moment(before), Err(TemporalError::ClockUnavailable));
        let after = moment(UNIX_EPOCH + second).expect("in range");
        assert_eq!(after.to_string(), "1970-01-01T00:00:01Z");
    }

    #[test]
    fn the_steady_clock_never_runs_backwards() {
        let clock = SystemSteadyClock::start();
        let first = clock.elapsed().expect("a reading");
        assert!(first >= Duration::ZERO);
        assert!(clock.elapsed().expect("a reading") >= first);
    }
}
