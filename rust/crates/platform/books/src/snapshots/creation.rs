//! Taking a snapshot: every component's bytes are captured and hashed under one cut. Edits not yet synced go in as
//! pending work under their own operation ids, never folded into the captured state.

use std::collections::BTreeMap;

use super::descriptor::SnapshotDescriptor;
use crate::foundation::book_type::Classification;
use crate::foundation::identity::BookId;

/// A snapshot as taken: its descriptor, the captured bytes, and the pending work carried beside them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub descriptor: SnapshotDescriptor,
    pub bytes: BTreeMap<String, Vec<u8>>,
    pub pending_operations: Vec<String>,
}

pub fn take(
    book: &BookId,
    classification: &Classification,
    through_sequence: i64,
    taken_at: &str,
    components: BTreeMap<String, Vec<u8>>,
    pending_operations: Vec<String>,
) -> Snapshot {
    let parts = components
        .iter()
        .map(|(name, bytes)| (name.clone(), vimbai_common::hash::sha256_hex(bytes)))
        .collect::<BTreeMap<_, _>>();
    let id =
        vimbai_common::hash::sha256_hex(format!("{book}|{through_sequence}|{parts:?}").as_bytes());
    Snapshot {
        descriptor: SnapshotDescriptor {
            id: format!("snapshot-{}", &id[..24]),
            book: book.clone(),
            classification: classification.clone(),
            through_sequence,
            taken_at: taken_at.to_owned(),
            parts,
        },
        bytes: components,
        pending_operations,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::book_type::BookTypeId;

    #[test]
    fn pending_edits_stay_beside_the_captured_state() {
        let book = BookId::parse("b").unwrap();
        let kind = Classification::Resolved {
            profile: BookTypeId::Personal,
            edition: 1,
        };
        let snapshot = take(
            &book,
            &kind,
            10,
            "t",
            [("ledger".into(), b"l".to_vec())].into(),
            vec!["op-7".into()],
        );
        assert_eq!(snapshot.pending_operations, ["op-7"]);
        assert_eq!(
            snapshot.descriptor.parts["ledger"],
            vimbai_common::hash::sha256_hex(b"l")
        );
        let again = take(
            &book,
            &kind,
            10,
            "later",
            [("ledger".into(), b"l".to_vec())].into(),
            vec![],
        );
        assert_eq!(snapshot.descriptor.id, again.descriptor.id);
    }
}
