//! When two copies of a history disagree, both are shown with where they part, and neither is chosen. Settling which is right is for a
//! person with authority, and history is never rewritten to make them agree.

use crate::integrity::hash_chains::Committed;
use crate::integrity::history::fork_detection::{find_fork, Fork};

#[derive(Debug, PartialEq, Eq)]
pub struct Conflict<'a> {
    pub at: u64,
    pub ours: &'a [Committed],
    pub theirs: &'a [Committed],
}

pub fn conflict<'a>(ours: &'a [Committed], theirs: &'a [Committed]) -> Option<Conflict<'a>> {
    match find_fork(ours, theirs) {
        Fork::None => None,
        Fork::At(at) => Some(Conflict { at, ours, theirs }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::domain_separation::Purpose;
    use crate::integrity::digest::Digest;

    #[test]
    fn both_sides_are_kept_and_neither_is_chosen() {
        let digest = |byte| Digest {
            purpose_code: Purpose::Journal.code(),
            bytes: [byte; 32],
        };
        let at = |seq, byte| Committed {
            sequence: seq,
            predecessor: digest(0),
            digest: digest(byte),
        };
        let ours = [at(1, 1), at(2, 2)];
        let theirs = [at(1, 1), at(2, 3)];
        let found = conflict(&ours, &theirs).unwrap();
        assert_eq!(found.at, 2);
        assert_eq!((found.ours.len(), found.theirs.len()), (2, 2));
        assert!(conflict(&ours, &ours).is_none());
    }
}
