//! Load the confirmed device checkpoint from the authoritative store.

use vimbai_store::{BookScope, Graph, Records, StoreError, OFFLINE_CONFIRMATION_HEAD};

use crate::offline_security::{
    permissions::lease::VerifiedLease, transactions::sequence_requirements::SequenceAnchor,
};

pub(crate) fn load(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    lease: &VerifiedLease,
) -> Result<Option<SequenceAnchor>, StoreError> {
    let id = vimbai_store::offline_confirmation::head_id(scope, lease.device_id(), lease.digest());
    let head = match Records::new(graph, OFFLINE_CONFIRMATION_HEAD).get(scope, &id) {
        Ok(head) => head,
        Err(StoreError::NotFound) => return Ok(None),
        Err(error) => return Err(error),
    };
    super::rollback_detection::read_anchor(&head, &id, scope, lease.device_id(), lease.digest())
        .map(Some)
}
