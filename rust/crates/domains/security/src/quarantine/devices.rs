//! Authorise and commit one terminal device quarantine through the native store.

use serde_json::Value;
use vimbai_store::{device_quarantine::DeviceQuarantine, Graph, StoreError};

use crate::{
    context::builder::SecurityContext, evaluation::EvaluationBudget,
    policies::registry::StoredAuthority,
};

use super::{evidence, policy, scope::Selection};

pub fn quarantine(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    authority: &StoredAuthority,
    payload: &Value,
    evaluation: EvaluationBudget,
    operation_key: &str,
) -> Result<Value, StoreError> {
    let selection = Selection::from_payload(payload)?;
    let guard = policy::authorise(context, authority, &selection, evaluation, operation_key)?;
    let receipt = graph.store_quarantine_device(
        context.scope(),
        DeviceQuarantine {
            device_id: selection.device,
            replacement_device_id: selection.replacement,
            reason: selection.reason,
            security: &guard,
        },
    )?;
    evidence::require_receipt(&receipt, &selection)?;
    Ok(receipt)
}
