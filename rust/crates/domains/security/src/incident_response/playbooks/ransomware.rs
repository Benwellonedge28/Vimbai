//! Require isolation and clean restoration against a protected ledger checkpoint.

use super::{Checkpoint::*, Playbook};

pub(super) const PLAN: Playbook = Playbook {
    containment: &[BookBoundaryContained, BackupIsolated],
    remediation: &[CleanEnvironmentVerified, RestoreSourceVerified],
    recovery: &[RestorationVerified, ProtectedHistoryVerified],
};
