//! Why a checkpoint is trusted: who issued it, whether it was kept apart from the ledger it marks, and the state of the key that signed
//! it, at signing and now. A checkpoint kept only in the ledger's own database is untrusted, whoever wrote it.

use crate::integrity::checkpoints::signed_evidence::SignatureEvidence;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyStatus {
    Valid,
    Revoked,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrustReference {
    pub issuer: String,
    /// True only when the checkpoint was kept where the ledger's administrator cannot rewrite it.
    pub kept_apart: bool,
    pub signature: Option<SignatureEvidence>,
    pub key_at_signing: KeyStatus,
    pub key_now: KeyStatus,
}
