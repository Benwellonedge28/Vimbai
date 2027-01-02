//! Each entry counts once: two entries with equal facts and different identities are two entries; the same entry read twice is one.

use std::collections::BTreeSet;

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

/// The entries with each identity once, refusing one identity with two different bodies.
pub fn distinct(entries: &[Entry]) -> Result<Vec<&Entry>, LedgerError> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut out = Vec::new();
    for one in entries {
        if seen.insert(one.id.as_str()) {
            out.push(one);
        } else if out.iter().any(|kept| kept.id == one.id && *kept != one) {
            return Err(LedgerError::DuplicateEntry {
                entry: one.id.to_string(),
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn equal_entries_with_different_ids_count_twice_and_a_repeated_read_counts_once() {
        let lines = || vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")];
        let (a, b) = (entry("b", "e1", lines()), entry("b", "e2", lines()));
        assert_eq!(distinct(&[a.clone(), b, a.clone()]).unwrap().len(), 2);
        let other = entry(
            "b",
            "e1",
            vec![line("1", "cash", "6", "0"), line("2", "sales", "0", "6")],
        );
        assert!(distinct(&[a, other]).is_err());
    }
}
