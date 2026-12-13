//! Identify an expansion of access or loss of an acknowledgement safeguard.

use crate::evaluation::Obligation;

use super::{policy_binding::Change, Indicator};

pub(super) fn find(change: &Change<'_>, indicators: &mut Vec<Indicator>) {
    if change.newly_permitted() {
        indicators.push(Indicator::NewlyPermittedAccess);
    }
    if change.removed_step_up() {
        indicators.push(Indicator::StepUpRemoved);
    }
    if change.removed(Obligation::Warning) {
        indicators.push(Indicator::WarningRemoved);
    }
}
