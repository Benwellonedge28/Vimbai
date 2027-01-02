//! What moving a Book onto roles changed: each account before and after, by id. Equal counts prove nothing when an id is missing or
//! doubled, so either blocks the move.

use std::collections::BTreeSet;

pub fn blocking(before: &[&str], after: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    let mut seen = BTreeSet::new();
    for id in after {
        if !seen.insert(*id) {
            found.push(format!("{id} appears twice after the move"));
        }
    }
    for id in before {
        if !after.contains(id) {
            found.push(format!("{id} is missing after the move"));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_counts_with_a_missing_and_a_doubled_id_block_the_move() {
        let found = blocking(&["a", "b"], &["a", "a"]);
        assert_eq!(found.len(), 2);
        assert!(blocking(&["a", "b"], &["b", "a"]).is_empty());
    }
}
