//! Require revocation, verified account recovery and authorisation review.

use super::{Checkpoint::*, Playbook};

pub(super) const PLAN: Playbook = Playbook {
    containment: &[SessionsRevoked, CredentialDisabled],
    remediation: &[CredentialReplaced, PrivilegesReviewed],
    recovery: &[IdentityVerified, ProtectedHistoryVerified],
};
