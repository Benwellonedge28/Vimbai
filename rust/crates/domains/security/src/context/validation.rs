//! Bind the authenticated actor to the resolved storage scope.

use crate::foundation::errors::SecurityError;

use super::{authentication_evidence::AuthenticationEvidence, book::Book};

pub(super) fn require_actor_scope(
    authentication: &AuthenticationEvidence,
    book: &Book,
    now: i64,
) -> Result<(), SecurityError> {
    authentication.require_current(now)?;
    if authentication.actor().id() != book.scope().user_id.as_str() {
        return Err(SecurityError::ScopeMismatch);
    }
    Ok(())
}
