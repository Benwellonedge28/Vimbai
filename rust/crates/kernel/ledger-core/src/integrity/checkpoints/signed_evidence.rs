//! The result of a signature check done elsewhere, bound to the exact checkpoint bytes it was checked over. It holds no key: Security
//! signs, keeps keys and checks signatures, and says here which digest the signature it checked was over.

use crate::integrity::digest::Digest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignatureEvidence {
    /// The checkpoint digest the signature was found valid over.
    pub over: Digest,
    /// Which key signed, as Security names it.
    pub key: String,
    /// Which provider checked it.
    pub checked_by: String,
}

impl SignatureEvidence {
    /// A valid signature over other bytes proves nothing about this checkpoint.
    pub fn binds(&self, checkpoint_digest: &Digest) -> bool {
        self.over == *checkpoint_digest
    }
}
