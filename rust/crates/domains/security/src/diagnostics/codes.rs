//! Render stable security error codes from the domain error vocabulary.

use crate::foundation::errors::SecurityError;

pub(super) fn stable_code(error: SecurityError) -> &'static str {
    error.code()
}
