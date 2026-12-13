//! Verified approval facts carried into the policy archive transaction.

use crate::zero_trust::receipt::ApprovalSigner;

pub(crate) struct ApprovalEvidence<'a> {
    pub(crate) proposal_id: &'a str,
    pub(crate) digest: &'a str,
    pub(crate) proposed_by: &'a str,
    pub(crate) reviewers: &'a [String],
    pub(crate) quorum: usize,
    pub(crate) expires_at: u64,
    pub(crate) signer: &'a ApprovalSigner,
}
