//! Require peer restriction, submission review and authoritative reconciliation.

use super::{Checkpoint::*, Playbook};

pub(super) const PLAN: Playbook = Playbook {
    containment: &[PeerIsolated],
    remediation: &[OfflineGrantsRevoked, PendingSubmissionsReviewed],
    recovery: &[SynchronizationReconciled, ProtectedHistoryVerified],
};
