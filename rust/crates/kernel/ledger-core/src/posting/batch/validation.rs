//! A batch passes only when every member does. Balanced totals across the batch cannot hide a member that fails on its own.

use crate::foundation::errors::LedgerError;
use crate::invariants::double_entry::check_double_entry;
use crate::model::entry::Entry;

pub fn validate_batch(members: &[Entry]) -> Result<(), Vec<(String, LedgerError)>> {
    let failed: Vec<(String, LedgerError)> = members
        .iter()
        .filter_map(|one| {
            check_double_entry(one)
                .err()
                .map(|why| (one.id.to_string(), why))
        })
        .collect();
    if failed.is_empty() {
        Ok(())
    } else {
        Err(failed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn two_lopsided_members_that_offset_each_other_both_fail() {
        let over = entry(
            "b",
            "e1",
            vec![line("1", "cash", "6", "0"), line("2", "sales", "0", "5")],
        );
        let under = entry(
            "b",
            "e2",
            vec![line("1", "cash", "4", "0"), line("2", "sales", "0", "5")],
        );
        assert_eq!(validate_batch(&[over, under]).unwrap_err().len(), 2);
    }
}
