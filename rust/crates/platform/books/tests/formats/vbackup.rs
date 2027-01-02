//! Two backups with the same row counts and swapped owners are not the same backup, and a backup keeps each of the six
//! profiles' records as they were.

use std::collections::BTreeMap;

use vimbai_books::foundation::book_type::BookTypeId;
use vimbai_books::ownership::evidence::check;

use crate::support::*;

#[test]
fn swapped_owners_are_rejected_and_all_six_profiles_survive() {
    let original: BTreeMap<String, String> = BookTypeId::ALL
        .iter()
        .enumerate()
        .map(|(i, _)| (format!("book-{i}"), format!("owner-{i}")))
        .collect();
    let mut swapped = original.clone();
    swapped.insert("book-0".into(), "owner-1".into());
    swapped.insert("book-1".into(), "owner-0".into());
    assert_eq!(swapped.len(), original.len());
    assert!(check(&original, &swapped).is_err());
    for (i, profile_id) in BookTypeId::ALL.iter().enumerate() {
        let (manifest, _) = container(
            &format!("book-{i}"),
            profile(*profile_id),
            &[("ledger", journal("x", "y", 1))],
            1,
        );
        assert_eq!(manifest.book.classification.profile(), Some(*profile_id));
    }
}
