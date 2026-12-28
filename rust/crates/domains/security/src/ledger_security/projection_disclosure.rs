//! Disclose only contract fields after validating the scoped native snapshot.

use serde_json::{json, Value};
use vimbai_store::{
    protected_ledger_read::{LedgerRead, LedgerResource},
    read::field,
    BookScope, StoreError,
};

use crate::enforcement::field_disclosure;

use super::verification;

const ACCOUNT_FIELDS: &[&str] = &[
    "id",
    "book_id",
    "account_number",
    "name",
    "account_type",
    "normal_balance",
    "description",
    "role",
    "parent_account_number",
    "created_at",
    "updated_at",
];
const JOURNAL_FIELDS: &[&str] = &[
    "id",
    "book_id",
    "entry_date",
    "description",
    "reference_number",
    "source_module",
    "status",
    "reverses_entry_id",
    "recorded_in",
    "entry_hash",
    "prev_hash",
    "created_at",
    "updated_at",
];
const LINE_FIELDS: &[&str] = &[
    "id",
    "entry_id",
    "account_number",
    "debit",
    "credit",
    "description",
    "line_no",
    "side",
];

pub(super) fn disclose(
    scope: &BookScope,
    read: &LedgerRead<'_>,
    mut rows: Vec<Value>,
) -> Result<Value, StoreError> {
    let target_field = match read.resource {
        LedgerResource::Journal => "id",
        LedgerResource::Account => "account_number",
    };
    if rows.len() > read.row_probe {
        return Err(out_of_budget());
    }
    verification::require_ordered_rows(scope, read, &rows)?;
    if let Some(target) = read.target {
        if rows.is_empty() {
            return Err(StoreError::NotFound);
        }
        if rows.len() != 1 || field(&rows[0], target_field) != target {
            return Err(StoreError::Conflict(
                "protected ledger selector matched conflicting rows".into(),
            ));
        }
        return project(scope, read, rows.remove(0));
    }
    let has_more = rows.len() == read.row_probe;
    if has_more {
        rows.pop();
    }
    let items = rows
        .into_iter()
        .map(|record| project(scope, read, record))
        .collect::<Result<Vec<_>, _>>()?;
    let next_after_id = if has_more {
        items.last().map(|record| field(record, "id"))
    } else {
        None
    };
    Ok(json!({"items": items, "has_more": has_more, "next_after_id": next_after_id}))
}

fn project(scope: &BookScope, read: &LedgerRead<'_>, row: Value) -> Result<Value, StoreError> {
    let allowed = match read.resource {
        LedgerResource::Journal => JOURNAL_FIELDS,
        LedgerResource::Account => ACCOUNT_FIELDS,
    };
    let mut projected = field_disclosure::fields(&row, allowed)?;
    if let Some(probe) = read.line_probe {
        let lines = row["lines"]
            .as_array()
            .ok_or_else(|| StoreError::Conflict("invalid ledger line snapshot".into()))?;
        if lines.len() >= probe {
            return Err(out_of_budget());
        }
        verification::require_journal_lines(scope, field(&row, "id"), lines)?;
        let lines = lines
            .iter()
            .map(|line| field_disclosure::fields(line, LINE_FIELDS).map(Value::Object))
            .collect::<Result<Vec<_>, _>>()?;
        projected.insert("lines".into(), Value::Array(lines));
    }
    Ok(Value::Object(projected))
}

fn out_of_budget() -> StoreError {
    StoreError::Conflict("protected ledger disclosure exceeds its record budget".into())
}
