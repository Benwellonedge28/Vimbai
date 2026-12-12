//! Identify expanded access without a verified device registration in the evaluated context.

use crate::context::builder::SecurityContext;

use super::{policy_binding::Change, Indicator};

pub(super) fn find(change: &Change<'_>, context: &SecurityContext) -> Option<Indicator> {
    (change.newly_permitted() && context.device().is_none())
        .then_some(Indicator::NewlyPermittedWithoutDeviceEvidence)
}
