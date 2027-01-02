//! Each committed entry names the one before it: its predecessor is exactly the commitment of the entry one place earlier, and its place
//! is one more. A history where this fails anywhere is broken at that place.

use crate::foundation::errors::LedgerError;
use crate::integrity::digest::Digest;
use crate::integrity::hash_chains::Committed;

pub fn check_predecessors(start: Digest, committed: &[Committed]) -> Result<(), LedgerError> {
    let mut before = (0, start);
    for one in committed {
        if one.sequence != before.0 + 1 || one.predecessor != before.1 {
            return Err(LedgerError::ChainBroken {
                sequence: one.sequence,
                why: "it does not follow the entry before".to_owned(),
            });
        }
        before = (one.sequence, one.digest);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::genesis::genesis;
    use crate::integrity::hash_chains::commit_entry;
    use crate::tests::{budget, entry, line, scope};

    #[test]
    fn a_history_with_an_entry_left_out_breaks_at_the_gap() {
        let make = |id: &str| {
            entry(
                "b",
                id,
                vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
            )
        };
        let start = genesis(&scope("b"), &mut budget()).unwrap();
        let first = commit_entry(&make("e1"), 1, start, &mut budget()).unwrap();
        let second = commit_entry(&make("e2"), 2, first.digest, &mut budget()).unwrap();
        let third = commit_entry(&make("e3"), 3, second.digest, &mut budget()).unwrap();
        assert!(check_predecessors(start, &[first.clone(), second, third.clone()]).is_ok());
        assert!(check_predecessors(start, &[first, third]).is_err());
    }
}
