//! A clock whose readings the caller decides.

use std::collections::VecDeque;
use std::sync::Mutex;

use super::{SteadyClock, WallClock};
use crate::errors::TemporalError;
use crate::temporal::{Duration, Instant};

/// Gives one reading always, or a list of readings in turn. When the list is used up the clock is unavailable; it never goes on
/// with the real time.
#[derive(Debug)]
pub struct Supplied<T>(Readings<T>);

#[derive(Debug)]
enum Readings<T> {
    Fixed(T),
    InTurn(Mutex<VecDeque<T>>),
}

impl<T: Copy> Supplied<T> {
    pub fn fixed(reading: T) -> Self {
        Supplied(Readings::Fixed(reading))
    }

    pub fn in_turn(readings: impl IntoIterator<Item = T>) -> Self {
        Supplied(Readings::InTurn(Mutex::new(readings.into_iter().collect())))
    }

    fn next(&self) -> Result<T, TemporalError> {
        let unavailable = TemporalError::ClockUnavailable;
        match &self.0 {
            Readings::Fixed(reading) => Ok(*reading),
            Readings::InTurn(readings) => {
                let mut readings = readings.lock().map_err(|_| unavailable)?;
                readings.pop_front().ok_or(unavailable)
            }
        }
    }
}

impl WallClock for Supplied<Instant> {
    fn now(&self) -> Result<Instant, TemporalError> {
        self.next()
    }
}

impl SteadyClock for Supplied<Duration> {
    fn elapsed(&self) -> Result<Duration, TemporalError> {
        self.next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_used_up_clock_does_not_go_on_with_the_real_time() {
        let at = |seconds| Instant::from_unix_seconds(seconds).expect("in range");
        let clock = Supplied::in_turn([at(5), at(3)]);
        assert_eq!(clock.now(), Ok(at(5)));
        assert_eq!(clock.now(), Ok(at(3)));
        for _ in 0..2 {
            assert_eq!(clock.now(), Err(TemporalError::ClockUnavailable));
        }
    }

    #[test]
    fn a_fixed_clock_stands_still() {
        let clock = Supplied::fixed(Duration::from_seconds(9));
        assert_eq!(clock.elapsed(), clock.elapsed());
        assert_eq!(clock.elapsed(), Ok(Duration::from_seconds(9)));
    }
}
