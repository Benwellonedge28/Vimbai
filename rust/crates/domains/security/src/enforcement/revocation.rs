//! Enforce the operation's admission scope through the adapter precondition.

use vimbai_store::{journal_security::JournalSecurityGuard, StoreError};

use crate::{
    concurrency_security::contract::AdmissionRequirement, context::builder::SecurityContext,
};

pub(crate) fn bind_journal_admission(
    context: &SecurityContext,
    requirement: AdmissionRequirement,
    guard: JournalSecurityGuard,
) -> Result<JournalSecurityGuard, StoreError> {
    match requirement.evidence(context)? {
        Some(admission) => guard.with_admission(context.scope(), admission),
        None => Ok(guard),
    }
}
