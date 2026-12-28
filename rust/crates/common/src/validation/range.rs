//! Whether a value is inside the range allowed.

use crate::errors::ValidationError;
use crate::primitives::ranges::Interval;

/// The value itself, if the range has it. It is never moved to the nearest end.
pub fn admit_in_range<T: Ord + Clone>(
    value: T,
    allowed: &Interval<T>,
) -> Result<T, ValidationError> {
    if allowed.contains(&value) {
        Ok(value)
    } else {
        Err(ValidationError::OutOfRange)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_outside_is_refused_and_not_moved_to_the_end() {
        let allowed = Interval::half_open(1, 10).expect("a range");
        assert_eq!(admit_in_range(1, &allowed), Ok(1));
        for outside in [0, 10, 11] {
            assert_eq!(
                admit_in_range(outside, &allowed),
                Err(ValidationError::OutOfRange)
            );
        }
        assert!(admit_in_range(1, &Interval::empty()).is_err());
    }
}
