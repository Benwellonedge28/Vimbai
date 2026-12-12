//! Validate a rotation without discarding the ability to verify a pinned predecessor.

use vimbai_store::{read::refused, StoreError};

use crate::key_policy::signing_keys::PublicationKey;

pub(crate) fn require_continuity(
    previous: &PublicationKey,
    successor: &PublicationKey,
) -> Result<(), StoreError> {
    let old = previous.lifetime();
    let new = successor.lifetime();
    if previous.id() == successor.id()
        || new.not_before <= old.not_before
        || new.not_before > old.publish_until
        || !previous.may_verify_at(new.not_before)
        || successor.publication_deadline() <= new.not_before
    {
        return Err(refused(
            "security key rotation would interrupt authority verification",
        ));
    }
    Ok(())
}
