//! What a clock has to offer. Code that needs one takes it as an argument, so that a test can supply its own.

use crate::errors::TemporalError;
use crate::temporal::{Duration, Instant};

/// Tells the present moment. It may jump, also backwards, when somebody sets it right.
pub trait WallClock {
    /// An unreadable clock is an error, and never 1970.
    fn now(&self) -> Result<Instant, TemporalError>;
}

/// Measures how long something takes. It never runs backwards, and says nothing about the date.
pub trait SteadyClock {
    /// Time since this clock was started.
    fn elapsed(&self) -> Result<Duration, TemporalError>;
}
