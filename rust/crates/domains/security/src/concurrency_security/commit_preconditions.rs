//! Find the earliest time the protected decision can change without a policy revision change.

use vimbai_store::{read::refused, StoreError};

use crate::{context::builder::SecurityContext, policies::registry::StoredAuthority};

use super::concurrent_policy_change;

pub(crate) fn journal_deadline(
    context: &SecurityContext,
    authority: &StoredAuthority,
    now_micros: i64,
) -> Result<i64, StoreError> {
    let credential = from_seconds(context.expires_at())
        .ok_or_else(|| refused("invalid journal credential deadline"))?;
    let policy = i64::try_from(authority.expires_at)
        .ok()
        .and_then(from_seconds)
        .unwrap_or(i64::MAX);
    // A future deny can begin while the request is waiting on the database.
    let deadline =
        concurrent_policy_change::limit(context, authority, now_micros, credential.min(policy));
    if deadline <= now_micros {
        return Err(refused("journal authorisation is already expired"));
    }
    Ok(deadline)
}

fn from_seconds(seconds: i64) -> Option<i64> {
    seconds.checked_mul(1_000_000)
}
