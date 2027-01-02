//! The snapshots of a Book over time. A type change by the same owner keeps the Book's earlier snapshots in its
//! history; a separately created Company has none of them.

use super::descriptor::SnapshotDescriptor;
use crate::foundation::identity::BookId;

pub fn of<'a>(snapshots: &'a [SnapshotDescriptor], book: &BookId) -> Vec<&'a SnapshotDescriptor> {
    let mut found: Vec<&SnapshotDescriptor> =
        snapshots.iter().filter(|one| &one.book == book).collect();
    found.sort_by_key(|one| one.through_sequence);
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshots::descriptor::sample;

    #[test]
    fn a_separate_company_sees_none_of_another_books_snapshots() {
        let old = sample();
        assert_eq!(of(std::slice::from_ref(&old), &old.book).len(), 1);
        assert!(of(&[old], &BookId::parse("new-company").unwrap()).is_empty());
    }
}
