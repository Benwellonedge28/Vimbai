//! Two copies of a Book's history fork where they hold different commitments at the same place. The first such place is reported; copies
//! that agree wherever both have an entry have not forked, though one may be longer.

use crate::integrity::hash_chains::Committed;

#[derive(Debug, PartialEq, Eq)]
pub enum Fork {
    None,
    At(u64),
}

pub fn find_fork(one: &[Committed], other: &[Committed]) -> Fork {
    for a in one {
        if let Some(b) = other.iter().find(|b| b.sequence == a.sequence) {
            if b.digest != a.digest {
                return Fork::At(a.sequence);
            }
        }
    }
    Fork::None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::genesis::genesis;
    use crate::integrity::hash_chains::commit_entry;
    use crate::tests::{budget, entry, line, scope};

    #[test]
    fn two_copies_that_differ_at_place_two_fork_there() {
        let make = |id: &str, amount: &str| {
            entry(
                "b",
                id,
                vec![
                    line("1", "cash", amount, "0"),
                    line("2", "sales", "0", amount),
                ],
            )
        };
        let start = genesis(&scope("b"), &mut budget()).unwrap();
        let first = commit_entry(&make("e1", "5"), 1, start, &mut budget()).unwrap();
        let ours = commit_entry(&make("e2", "5"), 2, first.digest, &mut budget()).unwrap();
        let theirs = commit_entry(&make("e2", "6"), 2, first.digest, &mut budget()).unwrap();
        assert_eq!(
            find_fork(&[first.clone(), ours.clone()], &[first.clone(), theirs]),
            Fork::At(2)
        );
        assert_eq!(find_fork(&[first.clone(), ours], &[first]), Fork::None);
    }
}
