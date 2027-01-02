//! Committing to a long history as it streams past: a Merkle root is given only once every entry has been seen. A stream that stopped
//! part way reports how far it got and gives no root.

use vimbai_common::validation::WorkBudget;

use crate::foundation::errors::LedgerError;
use crate::integrity::merkle::construction::root_of;

#[derive(Debug, PartialEq, Eq)]
pub enum StreamedRoot {
    Root([u8; 32]),
    Incomplete { seen: usize, expected: usize },
}

pub fn streamed_root(
    seen: &[&[u8]],
    expected: usize,
    budget: &mut WorkBudget,
) -> Result<StreamedRoot, LedgerError> {
    if seen.len() != expected {
        return Ok(StreamedRoot::Incomplete {
            seen: seen.len(),
            expected,
        });
    }
    root_of(seen, budget).map(StreamedRoot::Root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::budget;

    #[test]
    fn a_stream_that_stopped_early_gives_no_root() {
        let (a, b): (&[u8], &[u8]) = (b"a", b"b");
        assert_eq!(
            streamed_root(&[a], 2, &mut budget()),
            Ok(StreamedRoot::Incomplete {
                seen: 1,
                expected: 2
            })
        );
        assert!(matches!(
            streamed_root(&[a, b], 2, &mut budget()),
            Ok(StreamedRoot::Root(_))
        ));
    }
}
