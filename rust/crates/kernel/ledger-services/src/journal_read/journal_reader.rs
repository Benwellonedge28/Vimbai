//! The journal as the store holds it, read whole for a Book: each entry with its lines in the order they were numbered. Posted
//! entries are the journal; drafts and anything else are kept apart and never mixed into it.

use serde_json::Value;
use vimbai_common::Money;
use vimbai_store::read::{field, journal_amount};
use vimbai_store::{Graph, Records, JOURNAL_ENTRY, JOURNAL_LINE};

use crate::foundation::{ServiceError, ServiceScope};
use crate::journal_read::journal_reference::JournalRef;
use crate::journal_read::source_reference::SourceRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineRecord {
    /// The line's number in its entry, from 1.
    pub ordinal: u32,
    pub account: String,
    pub debit: Money,
    pub credit: Money,
    pub currency: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalRecord {
    pub reference: JournalRef,
    pub effective: String,
    /// When it was recorded, as the store wrote it.
    pub recorded: String,
    pub status: String,
    pub source: SourceRef,
    pub transaction: Option<String>,
    pub description: String,
    pub lines: Vec<LineRecord>,
    /// How many lines the entry declares, when it declares it.
    pub declared_lines: Option<u32>,
}

impl JournalRecord {
    pub fn posted(&self) -> bool {
        self.status == "posted"
    }

    pub fn of(book: &str, entry: &Value) -> Result<Self, ServiceError> {
        let mut lines = Vec::new();
        for (index, line) in entry
            .get("lines")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let ordinal = line
                .get("line_no")
                .and_then(Value::as_u64)
                .map(|number| number as u32)
                .unwrap_or(index as u32 + 1);
            lines.push(LineRecord {
                ordinal,
                account: field(line, "account_number").to_owned(),
                debit: journal_amount(line, "debit")?,
                credit: journal_amount(line, "credit")?,
                currency: field(line, "currency").to_owned(),
            });
        }
        lines.sort_by_key(|line| line.ordinal);
        let optional = |key: &str| Some(field(entry, key).to_owned()).filter(|one| !one.is_empty());
        Ok(Self {
            reference: JournalRef {
                book: book.to_owned(),
                id: field(entry, "id").to_owned(),
                revision: field(entry, "updated_at").to_owned(),
            },
            effective: field(entry, "entry_date").to_owned(),
            recorded: field(entry, "created_at").to_owned(),
            status: field(entry, "status").to_owned(),
            source: SourceRef {
                module: field(entry, "source_module").to_owned(),
                reference: field(entry, "reference_number").to_owned(),
            },
            transaction: optional("transaction_id"),
            description: field(entry, "description").to_owned(),
            lines,
            declared_lines: entry
                .get("line_count")
                .and_then(Value::as_u64)
                .map(|count| count as u32),
        })
    }
}

/// The journal of a Book: posted entries, and everything else apart.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Journal {
    pub posted: Vec<JournalRecord>,
    pub pending: Vec<JournalRecord>,
}

pub fn read<G: Graph + ?Sized>(graph: &G, scope: &ServiceScope) -> Result<Journal, ServiceError> {
    let rows =
        Records::new(graph, JOURNAL_ENTRY).every_with_children(&scope.store(), JOURNAL_LINE)?;
    from_rows(scope.book.as_str(), &rows)
}

pub fn from_rows(book: &str, rows: &[Value]) -> Result<Journal, ServiceError> {
    let mut journal = Journal::default();
    for row in rows {
        let record = JournalRecord::of(book, row)?;
        if record.posted() {
            journal.posted.push(record);
        } else {
            journal.pending.push(record);
        }
    }
    crate::journal_read::ordering::order(&mut journal.posted);
    crate::journal_read::ordering::order(&mut journal.pending);
    Ok(journal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_draft_is_kept_apart_from_the_journal() {
        let rows = [
            json!({"id": "e1", "status": "posted", "entry_date": "2026-01-02", "created_at": "t1",
                   "lines": [{"account_number": "1000", "debit": "5", "credit": "0", "line_no": 2},
                             {"account_number": "4000", "debit": "0", "credit": "5", "line_no": 1}]}),
            json!({"id": "e2", "status": "draft", "entry_date": "2026-01-03", "created_at": "t2", "lines": []}),
        ];
        let journal = from_rows("b", &rows).unwrap();
        assert_eq!(journal.posted.len(), 1);
        assert_eq!(journal.pending.len(), 1);
        assert_eq!(
            journal.posted[0].lines[0].account, "4000",
            "lines in their numbered order"
        );
    }
}
