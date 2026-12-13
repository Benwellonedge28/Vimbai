//! Refuse to carry stale identity or policy evidence into a new commit window.

use vimbai_store::{read::refused, StoreError};

use crate::{context::builder::SecurityContext, policies::registry::StoredAuthority};

pub(crate) fn require_current(
    context: &SecurityContext,
    authority: &StoredAuthority,
    checked_at_micros: i64,
) -> Result<(), StoreError> {
    authority.require_scope(context)?;
    let now = checked_at_micros.div_euclid(1_000_000);
    context
        .require_current(now)
        .map_err(|error| StoreError::Forbidden(error.code().into()))?;
    if u64::try_from(now).map_or(true, |now| now >= authority.expires_at) {
        return Err(refused("journal approval authority expired"));
    }
    Ok(())
}
