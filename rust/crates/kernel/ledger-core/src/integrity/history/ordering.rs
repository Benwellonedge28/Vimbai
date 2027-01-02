//! A history's order is its positions, not the times written on its entries. Entries recorded with earlier times at later positions are
//! in order; positions out of order are not.

use crate::foundation::errors::LedgerError;
use crate::integrity::hash_chains::Committed;

pub fn check_order(committed: &[Committed]) -> Result<(), LedgerError> {
    for pair in committed.windows(2) {
        if pair[1].sequence <= pair[0].sequence {
            return Err(LedgerError::ChainBroken {
                sequence: pair[1].sequence,
                why: "it is not after the entry before".to_owned(),
            });
        }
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
    fn a_later_position_with_an_earlier_clock_time_is_still_in_order() {
        let mut late = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        late.recorded_at = "2027-01-02T00:00:00Z".into();
        let mut early = entry("b", "e2", late.lines.clone());
        early.recorded_at = "2027-01-01T00:00:00Z".into();
        let start = genesis(&scope("b"), &mut budget()).unwrap();
        let first = commit_entry(&late, 1, start, &mut budget()).unwrap();
        let second = commit_entry(&early, 2, first.digest, &mut budget()).unwrap();
        assert!(check_order(&[first.clone(), second.clone()]).is_ok());
        assert!(check_order(&[second, first]).is_err());
    }
}
