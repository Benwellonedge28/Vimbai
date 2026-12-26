//! Moments and local times as older versions stored them.

use crate::errors::{CommonError, ConversionError, TemporalError};
use crate::numeric::approximation::read_finite;
use crate::numeric::fractions::Rational;
use crate::temporal::{read_moment, Instant, UtcOffset};
use crate::validation::WorkBudget;

/// Seconds since 1970 in UTC, printed from a float: `1790000000.123456`. The moment is exactly what is printed; how fine the clock really
/// was is not known. Anything finer than a nanosecond is refused.
pub fn legacy_seconds(text: &str, budget: &mut WorkBudget) -> Result<Instant, CommonError> {
    let seconds = read_finite(text, budget)?;
    if seconds.scale().get().unsigned_abs() > 400 {
        return Err(TemporalError::OutOfRange.into());
    }
    let seconds = Rational::from_decimal(&seconds, budget)?;
    let billion = Rational::from_integer(1_000_000_000.into());
    let nanoseconds = seconds.times(&billion, budget)?;
    if *nanoseconds.denominator() != 1.into() {
        return Err(ConversionError::Inexact.into());
    }
    let whole = i128::try_from(nanoseconds.numerator());
    Ok(Instant::from_unix_nanoseconds(
        whole.map_err(|_| TemporalError::OutOfRange)?,
    )?)
}

/// A date and time that was stored without an offset, from a place whose offset at that moment the caller knows. When the text has an
/// offset after all, it has to be the same one.
pub fn legacy_local_time(text: &str, known: UtcOffset) -> Result<Instant, CommonError> {
    let written = read_moment(text)?;
    match written.offset {
        Some(offset) if offset != known => Err(TemporalError::InvalidOffset.into()),
        _ => Ok(written.local.at(known)?),
    }
}

#[cfg(test)]
mod tests {
    use super::super::legacy_decimal_text::tests::budget;
    use super::*;

    #[test]
    fn old_seconds_give_exactly_the_moment_that_was_printed() {
        let read = |text: &str| legacy_seconds(text, &mut budget()).map(|at| at.to_string());
        for (text, moment) in [
            ("0", "1970-01-01T00:00:00Z"),
            ("1790000000.123456", "2026-09-21T14:13:20.123456Z"),
            ("1.79e9", "2026-09-21T14:13:20Z"),
            ("-0.5", "1969-12-31T23:59:59.5Z"),
        ] {
            assert_eq!(read(text), Ok(moment.into()));
        }
        assert_eq!(read("0.0000000001"), Err(ConversionError::Inexact.into()));
        assert_eq!(read("1e300"), Err(TemporalError::OutOfRange.into()));
        assert_eq!(read("1e99999"), Err(TemporalError::OutOfRange.into()));
        assert!(read("NaN").is_err() && read("").is_err());
    }

    #[test]
    fn an_offset_comes_from_the_caller_and_never_from_nowhere() {
        let two_ahead = UtcOffset::from_minutes(120).expect("an offset");
        let read = |text| legacy_local_time(text, two_ahead).map(|at| at.to_string());
        let moment = Ok("2026-01-31T06:30:00Z".to_string());
        assert_eq!(read("2026-01-31T08:30:00"), moment);
        assert_eq!(read("2026-01-31T08:30:00+02:00"), moment);
        assert_eq!(
            read("2026-01-31T06:30:00Z"),
            Err(TemporalError::InvalidOffset.into())
        );
    }
}
