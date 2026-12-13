//! Content-bound identity of a signed protection policy revision.

use crate::cryptographic_policy::hashing_requirements;
use crate::foundation::versions::RevisionId;
use vimbai_store::StoreError;

pub(crate) fn of_payload(payload: &str) -> String {
    hashing_requirements::signed_payload_revision(payload)
}

pub(crate) fn validate_revision(revision: &str) -> Result<(), StoreError> {
    RevisionId::parse(revision).map(|_| ())
}
