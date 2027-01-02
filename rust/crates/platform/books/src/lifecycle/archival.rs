//! Archiving a Book: its record ids, its profile lineage and its scope are sealed as they are. Archiving writes a seal
//! beside the records; it never rewrites a live record.

use crate::foundation::book_type::Classification;
use crate::foundation::identity::BookId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seal {
    pub book: BookId,
    pub record_ids: Vec<String>,
    pub classification: Classification,
    pub scope: Option<String>,
    pub digest: String,
}

/// Seal the Book as it stands. The same records in any order give the same seal.
pub fn seal(
    book: &BookId,
    record_ids: &[String],
    classification: &Classification,
    scope: Option<&str>,
) -> Seal {
    let mut ids = record_ids.to_vec();
    ids.sort();
    ids.dedup();
    let digest = vimbai_common::hash::sha256_hex(
        format!("{book}|{}|{classification:?}|{scope:?}", ids.join(",")).as_bytes(),
    );
    Seal {
        book: book.clone(),
        record_ids: ids,
        classification: classification.clone(),
        scope: scope.map(str::to_owned),
        digest,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seal_covers_records_and_lineage() {
        let book = BookId::parse("b").unwrap();
        let legacy = Classification::Unresolved {
            legacy_tier: Some("nonprofit".into()),
        };
        let one = seal(&book, &["r2".into(), "r1".into()], &legacy, Some("org"));
        let two = seal(&book, &["r1".into(), "r2".into()], &legacy, Some("org"));
        assert_eq!(one, two);
        assert_ne!(
            one.digest,
            seal(&book, &["r1".into()], &legacy, Some("org")).digest
        );
    }
}
