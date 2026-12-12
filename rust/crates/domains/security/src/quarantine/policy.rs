//! Bind device containment to the current signed Book policy and admitted administrator.

use std::collections::BTreeSet;

use vimbai_store::{
    device_quarantine::canonical, journal_security::JournalSecurityGuard, read::refused, StoreError,
};

use crate::{
    book_security::access_requirements,
    context::{action::Action, builder::SecurityContext, resource::Resource},
    evaluation::{EvaluationBudget, ProtectedRequest},
    organisation_security::privileged_access,
    policies::registry::StoredAuthority,
};

use super::scope::Selection;

pub(super) fn authorise(
    context: &SecurityContext,
    authority: &StoredAuthority,
    selection: &Selection<'_>,
    evaluation: EvaluationBudget,
    operation_key: &str,
) -> Result<JournalSecurityGuard, StoreError> {
    let now = vimbai_common::clock::unix_seconds()
        .ok_or_else(|| StoreError::Graph("quarantine clock unavailable".into()))?;
    privileged_access::require_current_administration(context, now)?;
    let resource = Resource::new(context.scope().book_id.clone(), selection.device.to_owned())
        .map_err(|error| refused(error.code()))?;
    let action = Action::new("quarantine".into()).map_err(|error| refused(error.code()))?;
    let bytes = canonical(selection.device, selection.replacement, selection.reason);
    let attributes = selection.attributes();
    let decimals = BTreeSet::new();
    let request = ProtectedRequest::from_executor(
        "sync-device",
        &resource,
        &action,
        &bytes,
        &attributes,
        &decimals,
    )
    .map_err(|error| refused(error.code()))?;
    access_requirements::authorise_with_key(context, authority, &request, evaluation, operation_key)
}
