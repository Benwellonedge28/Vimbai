//! Require live hosted identity and durable admission for authoritative confirmation.

use vimbai_store::StoreError;

use crate::{
    concurrency_security::revocation_epoch,
    context::{builder::SecurityContext, provenance::Provenance},
};

pub(crate) fn require_connected(context: &SecurityContext) -> Result<(), StoreError> {
    if context.provenance() != Provenance::HostedAccessToken {
        return Err(StoreError::Forbidden(
            "offline confirmation requires a connected session".into(),
        ));
    }
    revocation_epoch::required_admission(context)?;
    Ok(())
}
