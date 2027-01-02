//! Reconciling the opening: the source identities in scope, the expected opening and what the ledger read back as
//! committed are compared separately.

use std::collections::BTreeSet;

pub fn missing_from_readback<'a>(expected: &[&'a str], committed: &[&str]) -> Vec<&'a str> {
    let committed: BTreeSet<&str> = committed.iter().copied().collect();
    expected
        .iter()
        .copied()
        .filter(|id| !committed.contains(id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_lines_are_named() {
        assert_eq!(
            missing_from_readback(&["ob-1", "ob-2"], &["ob-1"]),
            vec!["ob-2"]
        );
    }
}
