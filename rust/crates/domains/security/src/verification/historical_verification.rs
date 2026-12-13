//! Reconstruct the full stored journal from its protected Book snapshot.

use std::collections::BTreeMap;

use serde_json::Value;
use vimbai_store::{
    protected_reporting::{
        ReportRead, LEDGER_CHECKPOINT_CANDIDATE, LEDGER_INTEGRITY, LEDGER_RECOVERY_READINESS,
    },
    read::{field, refused},
    BookScope, Graph, StoreError, JOURNAL_ENTRY, JOURNAL_LINE,
};

use crate::{
    book_security::reporting_disclosure, context::builder::SecurityContext,
    evaluation::EvaluationBudget, policies::registry::StoredAuthority,
};

pub fn load_journal(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    authority: &StoredAuthority,
    read: ReportRead<'_>,
    budget: EvaluationBudget,
) -> Result<Vec<Value>, StoreError> {
    if !matches!(
        read.operation,
        LEDGER_INTEGRITY | LEDGER_CHECKPOINT_CANDIDATE | LEDGER_RECOVERY_READINESS
    ) || !read
        .parameters
        .as_object()
        .is_some_and(|fields| fields.is_empty())
    {
        return Err(refused("ledger integrity requires an empty selector"));
    }
    let rows = reporting_disclosure::read_report_rows(graph, context, authority, read, budget)?;
    assemble(context.scope(), rows)
}

pub(crate) fn assemble(
    scope: &BookScope,
    rows: Vec<(String, Value)>,
) -> Result<Vec<Value>, StoreError> {
    let incomplete = || {
        StoreError::Conflict(
            "ledger integrity snapshot has incomplete journal relationships".into(),
        )
    };
    let mut journals = BTreeMap::new();
    let mut lines = Vec::new();
    for (kind, row) in rows {
        match kind.as_str() {
            kind if kind == JOURNAL_ENTRY.label => {
                if row
                    .get("lines")
                    .is_some_and(|value| value.as_array().is_none_or(|lines| !lines.is_empty()))
                {
                    return Err(incomplete());
                }
                if journals
                    .insert(field(&row, "id").to_owned(), (row, Vec::new()))
                    .is_some()
                {
                    return Err(incomplete());
                }
            }
            kind if kind == JOURNAL_LINE.label => lines.push(row),
            _ => return Err(incomplete()),
        }
    }
    for line in lines {
        let (_, children) = journals
            .get_mut(field(&line, "entry_id"))
            .ok_or_else(incomplete)?;
        children.push(line);
    }
    journals
        .into_values()
        .map(|(mut journal, mut lines)| {
            lines.sort_by_key(|line| line["line_no"].as_u64());
            crate::ledger_security::verification::require_journal_lines(
                scope,
                field(&journal, "id"),
                &lines,
            )?;
            journal["lines"] = Value::Array(lines);
            Ok(journal)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn retains_nonposted_stamped_entries_and_rejects_orphan_lines() {
        let scope = BookScope::new("actor", "book");
        let journal = json!({"id":"j", "book_id":"book", "status":"draft", "entry_hash":"stamp"});
        let line =
            |id, number| json!({"id":id, "book_id":"book", "entry_id":"j", "line_no":number});
        let first = (JOURNAL_LINE.label.to_owned(), line("l1", 1));
        let second = (JOURNAL_LINE.label.to_owned(), line("l2", 2));
        let rows = vec![
            (JOURNAL_ENTRY.label.to_owned(), journal),
            second,
            first.clone(),
        ];
        let journal = assemble(&scope, rows).unwrap().pop().unwrap();
        assert_eq!(journal["status"], "draft");
        assert_eq!(journal["lines"][0]["id"], "l1");
        assert!(assemble(&scope, vec![first]).is_err());
    }
}
