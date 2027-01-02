//! Whether two snapshots hold the same thing. Equal descriptors do not show it; every required part has to be held by
//! both with the same bytes.

use std::collections::BTreeMap;

pub fn consistent(
    required: &[&str],
    one: &BTreeMap<String, Vec<u8>>,
    other: &BTreeMap<String, Vec<u8>>,
) -> bool {
    required.iter().all(|part| matches!((one.get(*part), other.get(*part)), (Some(left), Some(right)) if left == right))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_metadata_with_a_missing_part_is_not_consistent() {
        let full: BTreeMap<String, Vec<u8>> = [("ledger".to_string(), b"l".to_vec())].into();
        assert!(consistent(&["ledger"], &full, &full.clone()));
        assert!(!consistent(&["ledger"], &full, &BTreeMap::new()));
    }
}
