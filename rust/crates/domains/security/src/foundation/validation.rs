//! Require canonical opaque identifiers without changing their meaning.

use super::errors::SecurityError;

pub(crate) fn identifier(value: &str) -> Result<(), SecurityError> {
    if value.is_empty() || value.trim() != value || value.chars().any(char::is_control) {
        return Err(SecurityError::InvalidIdentifier);
    }
    Ok(())
}
