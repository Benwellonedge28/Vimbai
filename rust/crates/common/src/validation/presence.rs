//! Checking a value only when there is one.

use crate::errors::{CommonError, ValidationError};
use crate::primitives::values::Presence;

/// Check a value that must be there. Absent, null and present but wrong are three different errors.
pub fn admit_required<T, U>(
    value: Presence<T>,
    check: impl FnOnce(T) -> Result<U, CommonError>,
) -> Result<U, CommonError> {
    check(value.required()?)
}

/// Check a value that may be left out. Null is refused: leaving a value out and saying it is nothing are not the same request.
pub fn admit_optional<T, U>(
    value: Presence<T>,
    check: impl FnOnce(T) -> Result<U, CommonError>,
) -> Result<Option<U>, CommonError> {
    match value {
        Presence::Absent => Ok(None),
        Presence::Null => Err(ValidationError::Null.into()),
        Presence::Present(value) => check(value).map(Some),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn above_nothing(value: i32) -> Result<i32, CommonError> {
        if value > 0 {
            Ok(value)
        } else {
            Err(ValidationError::OutOfRange.into())
        }
    }

    #[test]
    fn a_missing_value_is_never_checked_and_never_passes_for_a_wrong_one() {
        let required = |value| admit_required(value, above_nothing);
        assert_eq!(required(Presence::Present(3)), Ok(3));
        assert_eq!(
            required(Presence::Present(0)),
            Err(ValidationError::OutOfRange.into())
        );
        assert_eq!(
            required(Presence::Absent),
            Err(ValidationError::Missing.into())
        );
        assert_eq!(required(Presence::Null), Err(ValidationError::Null.into()));
    }

    #[test]
    fn an_optional_value_may_be_left_out_but_not_null_or_wrong() {
        let optional = |value| admit_optional(value, above_nothing);
        assert_eq!(optional(Presence::Absent), Ok(None));
        assert_eq!(optional(Presence::Present(3)), Ok(Some(3)));
        assert!(optional(Presence::Null).is_err());
        assert!(optional(Presence::Present(0)).is_err());
    }
}
