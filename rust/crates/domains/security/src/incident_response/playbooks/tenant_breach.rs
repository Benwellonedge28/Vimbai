//! Require scoped containment and an independent isolation review.

use super::{Checkpoint::*, Playbook};

pub(super) const PLAN: Playbook = Playbook {
    containment: &[BookBoundaryContained],
    remediation: &[PrivilegesReviewed, ExposureAssessed],
    recovery: &[TenantIsolationVerified, ProtectedHistoryVerified],
};
