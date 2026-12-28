//! What an identifier may look like, and whether it is of the kind expected.

use super::{Identifier, Namespace};
use crate::errors::{CompatibilityError, RepresentationError};

/// In bytes.
pub const LONGEST_KEY: usize = 255;

/// Any visible text on one line, without spaces at the ends. Nothing is trimmed or changed, and the text is not repeated in the
/// error.
pub fn validate_key(key: &str) -> Result<(), RepresentationError> {
    let plain = !key.is_empty() && key.trim() == key && !key.chars().any(char::is_control);
    if plain && key.len() <= LONGEST_KEY {
        Ok(())
    } else {
        Err(RepresentationError::Malformed)
    }
}

/// Refuse an identifier of another kind or from another place, even when its key reads the same.
pub fn expect_namespace(id: &Identifier, expected: &Namespace) -> Result<(), CompatibilityError> {
    if id.namespace() == expected {
        Ok(())
    } else {
        Err(CompatibilityError::TypeMismatch)
    }
}
