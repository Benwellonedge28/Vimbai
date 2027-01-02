//! After a recovery two branches of a history may both look valid. Both are kept with what supports each, and no branch is chosen as
//! the one to write to; that is a decision for a person with authority.

use crate::integrity::digest::Digest;

#[derive(Debug, PartialEq, Eq)]
pub struct Branch {
    pub head: Digest,
    pub entries: u64,
    pub evidence: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RecoveredHistory {
    One(Branch),
    Divergent(Vec<Branch>),
}

pub fn recovered(mut branches: Vec<Branch>) -> Option<RecoveredHistory> {
    match branches.len() {
        0 => None,
        1 => branches.pop().map(RecoveredHistory::One),
        _ => Some(RecoveredHistory::Divergent(branches)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::domain_separation::Purpose;

    #[test]
    fn two_valid_looking_branches_are_both_kept() {
        let branch = |byte, entries| Branch {
            head: Digest {
                purpose_code: Purpose::Journal.code(),
                bytes: [byte; 32],
            },
            entries,
            evidence: vec!["walk".into()],
        };
        assert!(
            matches!(recovered(vec![branch(1, 10), branch(2, 11)]), Some(RecoveredHistory::Divergent(all)) if all.len() == 2)
        );
        assert!(matches!(
            recovered(vec![branch(1, 10)]),
            Some(RecoveredHistory::One(_))
        ));
    }
}
