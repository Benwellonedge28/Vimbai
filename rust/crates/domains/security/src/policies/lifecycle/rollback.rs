//! Resolve an eligible historical policy through the signed same-Book revision ancestry.

use vimbai_store::{read::field, Graph, Records, StoreError, SECURITY_AUTHORITY_REVISION};

use crate::{
    context::builder::SecurityContext,
    key_policy::provider_requirements::PublicationTrust,
    policies::registry::{verify_previous, HistoricalAuthority, SnapshotBudget},
};

use super::suspension::require_active;

#[allow(clippy::too_many_arguments)] // Compare explicit publication trust and candidate lineage inputs.
pub(crate) fn require_ancestor(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    trust: PublicationTrust<'_>,
    budget: SnapshotBudget,
    now: u64,
    current_revision: &str,
    current: &HistoricalAuthority,
    target: &str,
    candidate_configuration: &str,
) -> Result<(), StoreError> {
    let archive = Records::new(graph, SECURITY_AUTHORITY_REVISION);
    let mismatch = || StoreError::Conflict("security.policy.rollback_ancestor_mismatch".into());
    let mut successor = current_revision.to_owned();
    let mut revision = current.previous_revision.clone();
    for _ in 0..budget.records.get() {
        let predecessor = revision.ok_or_else(mismatch)?;
        let row = archive
            .get(context.scope(), &predecessor)
            .map_err(|error| match error {
                StoreError::NotFound => mismatch(),
                other => other,
            })?;
        if field(&row, "id") != predecessor
            || field(&row, "book_id") != context.scope().book_id
            || field(&row, "revision") != predecessor
            || field(&row, "successor") != successor
        {
            return Err(mismatch());
        }
        let historical = verify_previous(
            field(&row, "envelope"),
            trust,
            budget,
            context,
            &predecessor,
            now,
        )?;
        if predecessor == target {
            require_active(historical.transition.as_ref())?;
            if historical.configuration_digest != candidate_configuration {
                return Err(mismatch());
            }
            return Ok(());
        }
        successor = predecessor;
        revision = historical.previous_revision;
    }
    Err(StoreError::Conflict(
        "security.policy.rollback_ancestry_budget_exhausted".into(),
    ))
}
