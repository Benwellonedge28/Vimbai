//! A snapshot's descriptor: which Book, at which type edition, cut through which sequence, and the parts it should hold
//! with the digest of each. The descriptor on its own is a claim; only the parts themselves make a snapshot complete.

use std::collections::BTreeMap;

use crate::foundation::book_type::Classification;
use crate::foundation::identity::BookId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotDescriptor {
    pub id: String,
    pub book: BookId,
    pub classification: Classification,
    pub through_sequence: i64,
    pub taken_at: String,
    /// Component to the digest of its captured bytes.
    pub parts: BTreeMap<String, String>,
}

impl SnapshotDescriptor {
    /// Whether the descriptor alone shows the snapshot complete. It never does.
    pub fn proves_complete(&self) -> bool {
        false
    }
}

#[cfg(test)]
pub(crate) fn sample() -> SnapshotDescriptor {
    use crate::foundation::book_type::BookTypeId;
    SnapshotDescriptor {
        id: "s1".into(),
        book: BookId::parse("b").unwrap(),
        classification: Classification::Resolved {
            profile: BookTypeId::Hustle,
            edition: 1,
        },
        through_sequence: 40,
        taken_at: "2027-01-02T08:00:00Z".into(),
        parts: [
            (
                "ledger".to_string(),
                vimbai_common::hash::sha256_hex(b"ledger"),
            ),
            (
                "settings".to_string(),
                vimbai_common::hash::sha256_hex(b"settings"),
            ),
        ]
        .into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_descriptor_is_not_captured_evidence() {
        assert!(!sample().proves_complete());
    }
}
