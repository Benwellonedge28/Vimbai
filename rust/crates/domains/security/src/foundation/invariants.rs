//! Keep Book and organisation identity comparisons exact at protected boundaries.

use super::errors::SecurityError;

pub(crate) fn require_book(expected: &str, observed: &str) -> Result<(), SecurityError> {
    if expected != observed {
        return Err(SecurityError::ScopeMismatch);
    }
    Ok(())
}

pub(crate) fn require_scope(
    expected: (&str, Option<&str>),
    observed: (&str, Option<&str>),
) -> Result<(), SecurityError> {
    require_book(expected.0, observed.0)?;
    if expected.1 != observed.1 {
        return Err(SecurityError::ScopeMismatch);
    }
    Ok(())
}
