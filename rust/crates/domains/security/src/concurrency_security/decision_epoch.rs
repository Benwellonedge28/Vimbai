//! Capture the precise time interval in which the admitted decision may be used.

use vimbai_store::StoreError;

use crate::{context::builder::SecurityContext, policies::registry::StoredAuthority};

use super::{commit_preconditions, stale_decision};

pub(crate) struct DecisionEpoch {
    pub(crate) checked_at: i64,
    pub(crate) deadline: i64,
}

impl DecisionEpoch {
    pub(crate) fn capture(
        context: &SecurityContext,
        authority: &StoredAuthority,
        checked_at: i64,
    ) -> Result<Self, StoreError> {
        stale_decision::require_current(context, authority, checked_at)?;
        let deadline = commit_preconditions::journal_deadline(context, authority, checked_at)?;
        Ok(Self {
            checked_at,
            deadline,
        })
    }
}
