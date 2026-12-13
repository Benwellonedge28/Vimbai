//! Require revocation, replacement and verification against retained trust anchors.

use super::{Checkpoint::*, Playbook};

pub(super) const PLAN: Playbook = Playbook {
    containment: &[SigningKeyRevoked],
    remediation: &[ReplacementKeyProvisioned, AffectedArtifactsReviewed],
    recovery: &[TrustAnchorsVerified, ProtectedHistoryVerified],
};
