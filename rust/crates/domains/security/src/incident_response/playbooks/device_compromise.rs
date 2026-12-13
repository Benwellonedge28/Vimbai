//! Require durable quarantine and review of unconfirmed device activity.

use super::{Checkpoint::*, Playbook};

pub(super) const PLAN: Playbook = Playbook {
    containment: &[DeviceQuarantined],
    remediation: &[OfflineGrantsRevoked, PendingSubmissionsReviewed],
    recovery: &[SynchronizationReconciled, ProtectedHistoryVerified],
};
