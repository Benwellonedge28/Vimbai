//! Quarantine and release one Book by publishing an exact signed authority transition.

use vimbai_store::{Graph, StoreError};

use crate::{
    context::builder::SecurityContext,
    policies::{
        lifecycle::{approval::LifecycleApproval, suspension::Transition},
        repositories::AuthorityRepository,
    },
};

/// Restrict protected operations in the exact Book named by both signers.
pub fn quarantine<G: Graph + ?Sized>(
    repository: &AuthorityRepository<'_, G>,
    context: &SecurityContext,
    expected_current_revision: &str,
    envelope: &str,
    approval: LifecycleApproval<'_>,
) -> Result<String, StoreError> {
    repository.activate_exact_lifecycle(
        context,
        expected_current_revision,
        envelope,
        approval,
        Transition::Suspend,
    )
}

/// Release quarantine through a separately approved signed resumption.
pub fn release<G: Graph + ?Sized>(
    repository: &AuthorityRepository<'_, G>,
    context: &SecurityContext,
    expected_current_revision: &str,
    envelope: &str,
    approval: LifecycleApproval<'_>,
) -> Result<String, StoreError> {
    repository.activate_exact_lifecycle(
        context,
        expected_current_revision,
        envelope,
        approval,
        Transition::Resume,
    )
}
