//! Identify expanded access for a context without verified MFA.

use crate::context::builder::SecurityContext;

use super::{policy_binding::Change, Indicator};

pub(super) fn find(change: &Change<'_>, context: &SecurityContext) -> Option<Indicator> {
    (change.newly_permitted() && !context.has_verified_mfa())
        .then_some(Indicator::NewlyPermittedWithoutMfa)
}
