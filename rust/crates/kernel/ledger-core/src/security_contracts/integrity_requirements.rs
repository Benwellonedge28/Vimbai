//! Integrity evidence is for one exact edition, from a named verifier, over a stated part of the history. Evidence over part of the
//! history is never read as covering all of it.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegrityEvidence {
    pub edition: u32,
    pub verifier: String,
    pub covered_through: u64,
}

pub fn covers(evidence: &IntegrityEvidence, edition: u32, through: u64) -> bool {
    evidence.edition == edition && evidence.covered_through >= through
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evidence_through_forty_does_not_cover_fifty() {
        let held = IntegrityEvidence {
            edition: 1,
            verifier: "chain-walk".into(),
            covered_through: 40,
        };
        assert!(covers(&held, 1, 40));
        assert!(!covers(&held, 1, 50));
        assert!(!covers(&held, 2, 40));
    }
}
