//! Reading the journal a page at a time until the budget runs out or the caller stops. An interrupted read says how far it got and
//! that it is not complete.

use crate::context::execution_context::ExecutionContext;
use crate::foundation::completeness::Completeness;
use crate::journal_read::journal_reader::JournalRecord;
use crate::journal_read::ordering::key;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Streamed {
    pub read: Vec<JournalRecord>,
    pub last: Option<(String, String)>,
    pub coverage: Completeness,
}

pub fn stream(entries: &[JournalRecord], context: &ExecutionContext) -> Streamed {
    let mut read = Vec::new();
    for entry in entries {
        if !context.may_continue(read.len() as u64) {
            break;
        }
        read.push(entry.clone());
    }
    let coverage = if read.len() == entries.len() {
        Completeness::Complete
    } else {
        Completeness::Partial
    };
    Streamed {
        last: read.last().map(key),
        read,
        coverage,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    #[test]
    fn a_read_stopped_by_its_budget_says_how_far_it_got() {
        let rows: Vec<_> = (0..5).map(|n| json!({"id": format!("e{n}"), "status": "posted", "created_at": format!("t{n}"), "lines": []})).collect();
        let journal = from_rows("b", &rows).unwrap();
        let streamed = stream(
            &journal.posted,
            &ExecutionContext::new("read", Some(3), "test"),
        );
        assert_eq!(streamed.read.len(), 3);
        assert_eq!(streamed.coverage, Completeness::Partial);
        assert_eq!(streamed.last.unwrap().1, "e2");
    }
}
