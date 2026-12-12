//! Carry durable revocation evidence into the protected journal transaction.

use vimbai_store::{journal_admission::JournalAdmissionFence, StoreError};

use crate::context::{builder::SecurityContext, provenance::Provenance};

pub(crate) fn required_admission(
    context: &SecurityContext,
) -> Result<Option<&JournalAdmissionFence>, StoreError> {
    let admission = context.journal_admission();
    if context.provenance() == Provenance::HostedAccessToken && admission.is_none() {
        return Err(StoreError::Forbidden(
            "hosted protected journals require durable admission".into(),
        ));
    }
    Ok(admission)
}
