//! Where a posting came from and why: the source edition, the decision that allowed it and the entries it made. A payment provider saying
//! "settled" is not part of this; it is a separate fact.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostingProvenance {
    pub source: String,
    pub source_edition: u32,
    pub decision: String,
    pub entries: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provenance_keeps_the_source_edition_and_decision_with_the_entries() {
        let made = PostingProvenance {
            source: "inv-9".into(),
            source_edition: 2,
            decision: "d-1".into(),
            entries: vec!["e1".into()],
        };
        assert_eq!(
            (
                made.source_edition,
                made.decision.as_str(),
                made.entries.len()
            ),
            (2, "d-1", 1)
        );
    }
}
