//! The order things take in canonical bytes: fields by number, lines as recorded, dimensions by key. Nothing a platform's map or set
//! happens to do decides an order.

use crate::model::entry::Entry;

/// The order lines are committed in: as recorded, by their position.
pub fn line_order(entry: &Entry) -> Vec<&str> {
    entry.lines.iter().map(|one| one.id.as_str()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::genesis::genesis;
    use crate::integrity::hash_chains::commit_entry;
    use crate::tests::{budget, entry, line, scope};

    #[test]
    fn swapping_two_lines_changes_the_commitment_because_order_is_part_of_the_record() {
        let a = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let b = entry(
            "b",
            "e",
            vec![line("2", "sales", "0", "5"), line("1", "cash", "5", "0")],
        );
        assert_eq!(line_order(&a), vec!["1", "2"]);
        let start = genesis(&scope("b"), &mut budget()).unwrap();
        let commit = |one| commit_entry(one, 1, start, &mut budget()).unwrap().digest;
        assert_ne!(commit(&a), commit(&b));
    }
}
