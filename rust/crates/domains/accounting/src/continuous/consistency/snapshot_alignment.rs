//! Snapshot alignment: fact, policy and ledger-cut revisions must line up explicitly. Sharing a calendar date does not make
//! two snapshots coherent.

use super::super::Revisions;

pub fn aligned(a: &Revisions, b: &Revisions, _same_date: bool) -> bool {
    a == b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_date_is_not_alignment() {
        assert!(!aligned(
            &Revisions::new("book-b", 3, 1, 4),
            &Revisions::new("book-b", 3, 2, 4),
            true
        ));
        assert!(aligned(
            &Revisions::new("book-b", 3, 1, 4),
            &Revisions::new("book-b", 3, 1, 4),
            false
        ));
    }
}
