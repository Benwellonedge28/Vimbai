//! A length of time.

use crate::errors::TemporalError;

const NANOSECONDS: i128 = 1_000_000_000;

/// An exact length of time, negative when it runs backwards.
///
/// There is no way to make one from months or years, because those are not all equally long.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Duration(i128);

impl Duration {
    pub const ZERO: Duration = Duration(0);

    pub fn from_nanoseconds(nanoseconds: i128) -> Self {
        Duration(nanoseconds)
    }

    pub fn from_seconds(seconds: i64) -> Self {
        Duration(i128::from(seconds) * NANOSECONDS)
    }

    pub fn nanoseconds(self) -> i128 {
        self.0
    }

    pub fn plus(self, other: Self) -> Result<Self, TemporalError> {
        let sum = self.0.checked_add(other.0);
        sum.map(Duration).ok_or(TemporalError::OutOfRange)
    }

    pub fn minus(self, other: Self) -> Result<Self, TemporalError> {
        let difference = self.0.checked_sub(other.0);
        difference.map(Duration).ok_or(TemporalError::OutOfRange)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_add_exactly_and_do_not_wrap_around() {
        let tenth = Duration::from_nanoseconds(100_000_000);
        let mut total = Duration::ZERO;
        for _ in 0..10 {
            total = total.plus(tenth).expect("in range");
        }
        assert_eq!(total, Duration::from_seconds(1));
        assert_eq!(
            Duration::ZERO.minus(total).map(Duration::nanoseconds),
            Ok(-NANOSECONDS)
        );
        let longest = Duration::from_nanoseconds(i128::MAX);
        assert_eq!(longest.plus(tenth), Err(TemporalError::OutOfRange));
    }
}
