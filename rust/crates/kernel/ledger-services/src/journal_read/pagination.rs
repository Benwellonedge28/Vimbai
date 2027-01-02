//! Pages of the journal. A page's cursor carries the read it belongs to and the key it stopped after, so the next page neither skips
//! nor repeats an entry, and a cursor brought to another read is refused.

use crate::foundation::ServiceError;
use crate::journal_read::journal_reader::JournalRecord;
use crate::journal_read::ordering::key;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cursor {
    pub read: String,
    pub snapshot: String,
    pub after: (String, String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub entries: Vec<JournalRecord>,
    pub snapshot: String,
    pub next: Option<Cursor>,
}

pub fn page(
    entries: &[JournalRecord],
    read: &str,
    snapshot: &str,
    cursor: Option<&Cursor>,
    size: usize,
) -> Result<Page, ServiceError> {
    if let Some(cursor) = cursor {
        if cursor.read != read {
            return Err(ServiceError::Refused(
                "that cursor belongs to another read".into(),
            ));
        }
        if cursor.snapshot != snapshot {
            return Err(ServiceError::IncompatibleCut);
        }
    }
    let after = cursor.map(|one| one.after.clone());
    let rest: Vec<&JournalRecord> = entries
        .iter()
        .filter(|entry| after.as_ref().is_none_or(|place| key(entry) > *place))
        .collect();
    let taken: Vec<JournalRecord> = rest.iter().take(size).map(|one| (*one).clone()).collect();
    let next = (rest.len() > size)
        .then(|| {
            taken.last().map(|last| Cursor {
                read: read.to_owned(),
                snapshot: snapshot.to_owned(),
                after: key(last),
            })
        })
        .flatten();
    Ok(Page {
        entries: taken,
        snapshot: snapshot.to_owned(),
        next,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    #[test]
    fn a_cursor_brought_to_another_snapshot_is_refused_and_pages_do_not_overlap() {
        let rows: Vec<_> = ["A", "B", "C"]
            .iter()
            .map(|id| json!({"id": id, "status": "posted", "created_at": format!("t{id}"), "lines": []}))
            .collect();
        let journal = from_rows("b", &rows).unwrap();
        let first = page(&journal.posted, "r", "S1", None, 2).unwrap();
        assert_eq!(first.entries.len(), 2);
        let cursor = first.next.clone().unwrap();
        assert_eq!(
            page(&journal.posted, "r", "S2", Some(&cursor), 2),
            Err(ServiceError::IncompatibleCut)
        );
        let second = page(&journal.posted, "r", "S1", Some(&cursor), 2).unwrap();
        assert_eq!(second.entries[0].reference.id, "C");
        assert!(second.next.is_none());
    }
}
