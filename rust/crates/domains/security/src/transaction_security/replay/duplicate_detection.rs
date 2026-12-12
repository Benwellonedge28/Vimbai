//! Distinguish a durable financial retry from competing input at the same sequence.

use vimbai_store::{
    offline_confirmation::receipt_id, read::field, BookScope, Graph, Records, StoreError,
    OFFLINE_CONFIRMATION,
};

use crate::{
    offline_security::transactions::sequence_requirements::SequenceAnchor,
    synchronisation_security::conflict_evidence,
};

pub(crate) fn require_confirmation(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    device: &str,
    current: &SequenceAnchor,
) -> Result<(), StoreError> {
    let id = receipt_id(scope, device, current.lease_digest(), current.sequence());
    let receipt = Records::new(graph, OFFLINE_CONFIRMATION)
        .get(scope, &id)
        .map_err(|error| match error {
            StoreError::NotFound => conflict_evidence::historic_confirmation(),
            other => other,
        })?;
    if receipt.get("restored").is_some()
        || field(&receipt, "id") != id
        || field(&receipt, "book_id") != scope.book_id
        || field(&receipt, "user_id") != scope.user_id
        || field(&receipt, "device_id") != device
        || field(&receipt, "lease_digest") != current.lease_digest()
        || receipt["sequence"].as_u64() != Some(current.sequence())
        || field(&receipt, "submission_digest") != current.submission_digest()
    {
        return Err(conflict_evidence::historic_confirmation());
    }
    Ok(())
}
