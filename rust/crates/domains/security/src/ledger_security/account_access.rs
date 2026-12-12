//! Bind account-chart disclosure to its own permissions and exact selector.

use serde_json::Value;
use vimbai_store::{
    protected_ledger_read::{LedgerRead, LedgerResource},
    Graph, StoreError,
};

use crate::{
    context::builder::SecurityContext, evaluation::EvaluationBudget,
    policies::registry::StoredAuthority, resource_security::pagination::PageBudget,
};

use super::journal_access;

pub fn read_account(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    authority: &StoredAuthority,
    account_number: &str,
    budget: EvaluationBudget,
) -> Result<Value, StoreError> {
    journal_access::execute(
        graph,
        context,
        authority,
        LedgerRead {
            resource: LedgerResource::Account,
            target: Some(account_number),
            after: None,
            start_date: None,
            end_date: None,
            row_probe: 2,
            line_probe: None,
        },
        budget,
    )
}

pub fn read_accounts(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    authority: &StoredAuthority,
    after: Option<&str>,
    page: PageBudget,
    budget: EvaluationBudget,
) -> Result<Value, StoreError> {
    journal_access::execute(
        graph,
        context,
        authority,
        LedgerRead {
            resource: LedgerResource::Account,
            target: None,
            after,
            start_date: None,
            end_date: None,
            row_probe: page.probe()?,
            line_probe: None,
        },
        budget,
    )
}
