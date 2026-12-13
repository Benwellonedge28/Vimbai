//! Require a current hosted identity for live Book recovery preflight.

use vimbai_store::{read::refused, StoreError};

use crate::context::{builder::SecurityContext, provenance::Provenance};

pub(crate) fn require_live_identity(
    context: &SecurityContext,
    now: u64,
) -> Result<u64, StoreError> {
    let now =
        i64::try_from(now).map_err(|_| refused("recovery authentication time is out of range"))?;
    if context.provenance() != Provenance::HostedAccessToken {
        return Err(StoreError::Forbidden(
            "recovery preflight requires a current hosted identity".into(),
        ));
    }
    context
        .require_current(now)
        .map_err(|error| StoreError::Forbidden(error.code().into()))?;
    let admission = context.journal_admission().ok_or_else(|| {
        StoreError::Forbidden("recovery preflight requires a durable session".into())
    })?;
    admission.require_scope(context.scope())?;
    u64::try_from(context.expires_at())
        .map_err(|_| refused("recovery session expiry is out of range"))
}
