//! Verify protected journal access and disclosure snapshots.

use vimbai_common::clock::unix_microseconds;
use vimbai_store::StoreError;

use crate::{
    concurrency_security::revocation_epoch, context::builder::SecurityContext,
    policies::registry::StoredAuthority, transaction_security::commit::decision_freshness,
};

/// Require the independent baseline grant before the application reads an entry.
/// The full scoped rule evaluation follows once accounting derives exact attributes.
pub fn require_reversal_lookup(
    context: &SecurityContext,
    authority: &StoredAuthority,
) -> Result<(), StoreError> {
    let now = unix_microseconds()
        .ok_or_else(|| StoreError::Graph("journal verification clock unavailable".into()))?;
    authority.require_scope(context)?;
    revocation_epoch::required_admission(context)?;
    decision_freshness::require_fresh_authority(context, authority, now)?;
    if !authority.role_permits(context.actor().id(), "journal:reverse", now) {
        return Err(StoreError::Forbidden(
            "journal reversal permission is required".into(),
        ));
    }
    Ok(())
}

use serde_json::Value;
use vimbai_store::{
    protected_ledger_read::{LedgerRead, LedgerResource},
    read::field,
    BookScope,
};

use crate::enforcement::record_disclosure;

pub(super) fn require_ordered_rows(
    scope: &BookScope,
    read: &LedgerRead<'_>,
    rows: &[Value],
) -> Result<(), StoreError> {
    let mut predecessor = read.after;
    for row in rows {
        record_disclosure::require_scoped(scope, row)?;
        let id = field(row, "id");
        if predecessor.is_some_and(|prior| prior >= id) {
            return Err(StoreError::Conflict(
                "protected ledger page order is invalid".into(),
            ));
        }
        if read.resource == LedgerResource::Journal {
            let date = field(row, "entry_date");
            if field(row, "status") != "posted"
                || read.start_date.is_some_and(|start| date < start)
                || read.end_date.is_some_and(|end| date > end)
            {
                return Err(StoreError::Conflict(
                    "protected journal is outside the selector".into(),
                ));
            }
        }
        predecessor = Some(id);
    }
    Ok(())
}

pub(crate) fn require_journal_lines(
    scope: &BookScope,
    journal: &str,
    lines: &[Value],
) -> Result<(), StoreError> {
    let invalid = || StoreError::Conflict("protected journal line sequence is invalid".into());
    if lines.len() < 2 {
        return Err(invalid());
    }
    for (index, line) in lines.iter().enumerate() {
        record_disclosure::journal_line(scope, journal, line)?;
        let position = u64::try_from(index)
            .ok()
            .and_then(|value| value.checked_add(1));
        if position.is_none() || line["line_no"].as_u64() != position {
            return Err(invalid());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn page_requires_scoped_rows_in_strict_selector_order() {
        let scope = BookScope::new("actor", "book");
        let read = LedgerRead {
            resource: LedgerResource::Journal,
            target: None,
            after: Some("a"),
            start_date: None,
            end_date: None,
            row_probe: 3,
            line_probe: None,
        };
        let row = json!({"id": "b", "book_id": "book", "status": "posted"});
        assert!(require_ordered_rows(&scope, &read, std::slice::from_ref(&row)).is_ok());
        assert!(require_ordered_rows(&scope, &read, &[row.clone(), row]).is_err());
        let wrong = json!({"id": "b", "book_id": "other", "status": "posted"});
        assert!(require_ordered_rows(&scope, &read, &[wrong]).is_err());
        let draft = json!({"id": "b", "book_id": "book", "status": "draft"});
        assert!(require_ordered_rows(&scope, &read, &[draft]).is_err());
    }

    #[test]
    fn journal_lines_require_the_parent_book_and_contiguous_positions() {
        let scope = BookScope::new("actor", "book");
        let first = json!({"id": "a", "entry_id": "entry", "book_id": "book", "line_no": 1});
        let second = json!({"id": "b", "entry_id": "entry", "book_id": "book", "line_no": 2});
        assert!(require_journal_lines(&scope, "entry", &[first.clone(), second.clone()]).is_ok());
        assert!(require_journal_lines(&scope, "entry", &[second, first]).is_err());
    }
}
