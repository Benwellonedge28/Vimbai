//! Match signed replica evidence to the active lease and authenticated tenant scope.

use vimbai_store::BookScope;

use crate::offline_security::permissions::lease::VerifiedLease;

use super::receipts::model::ReceiptDocument;

pub(crate) fn matches_lease(lease: &VerifiedLease, device: &str, digest: &str) -> bool {
    device == lease.device_id() && digest == lease.digest()
}

pub(crate) fn matches_receipt(
    receipt: &ReceiptDocument,
    scope: &BookScope,
    lease: &VerifiedLease,
) -> bool {
    receipt.book_id == scope.book_id
        && receipt.actor_id == scope.user_id
        && receipt.organisation_id.as_deref() == lease.organisation_id()
        && matches_lease(lease, &receipt.device_id, &receipt.lease_digest)
}
