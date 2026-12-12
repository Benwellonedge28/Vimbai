//! Highlight access expansion for scenarios using local authentication evidence.

use crate::context::{builder::SecurityContext, provenance::Provenance};

use super::{policy_binding::Change, Indicator};

pub(super) fn find(change: &Change<'_>, context: &SecurityContext) -> Option<Indicator> {
    (change.newly_permitted() && context.provenance() == Provenance::LocalAuthentication)
        .then_some(Indicator::LocalAuthenticationAccessExpanded)
}
