//! Check that an operation stays within the admitted organisation authority.

use crate::{context::builder::SecurityContext, foundation::errors::SecurityError};

pub(crate) fn require_organisation(
    context: &SecurityContext,
    expected: Option<&str>,
) -> Result<(), SecurityError> {
    if context.organisation().id() != expected {
        return Err(SecurityError::ScopeMismatch);
    }
    Ok(())
}
