//! Execute an authorised accounting-period command through the native ledger store.

use serde_json::Value;
use vimbai_store::{
    protected_period::{PeriodChange, PeriodOperation},
    Graph, StoreError,
};

use crate::{
    context::builder::SecurityContext, evaluation::EvaluationBudget,
    ledger_security::period_access, policies::registry::StoredAuthority,
};

pub fn execute_period_change(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    authority: &StoredAuthority,
    operation: PeriodOperation,
    fields: &Value,
    budget: EvaluationBudget,
    operation_key: &str,
) -> Result<Value, StoreError> {
    let security =
        period_access::authorise(context, authority, operation, fields, budget, operation_key)?;
    graph.store_change_protected_period(
        context.scope(),
        PeriodChange {
            operation,
            fields,
            security: &security,
        },
    )
}
