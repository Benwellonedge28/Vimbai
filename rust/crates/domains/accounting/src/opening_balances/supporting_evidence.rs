//! Supporting evidence: the original source references, their authority and each dated verification edition are kept.

pub struct Evidence {
    pub source: String,
    pub authority: String,
    pub verifications: Vec<(String, u32)>,
}

pub fn latest_verification(evidence: &Evidence) -> Option<&(String, u32)> {
    evidence
        .verifications
        .iter()
        .max_by_key(|(_, edition)| *edition)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn earlier_verifications_stay() {
        let evidence = Evidence {
            source: "tb-2026".into(),
            authority: "auditor".into(),
            verifications: vec![("2027-01-03".into(), 1), ("2027-01-09".into(), 2)],
        };
        assert_eq!(latest_verification(&evidence).unwrap().1, 2);
        assert_eq!(evidence.verifications.len(), 2);
    }
}
