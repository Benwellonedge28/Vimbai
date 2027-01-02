//! Restricted funds: the specific authority, the constraints and the evidence for each release are kept through
//! corrections and report revisions.

pub struct Release<'a> {
    pub authority: &'a str,
    pub evidence: Option<&'a str>,
}

pub fn releasable(release: &Release, constraints_met: bool) -> bool {
    constraints_met && release.evidence.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_needs_evidence_and_met_constraints() {
        assert!(!releasable(
            &Release {
                authority: "donor deed",
                evidence: None
            },
            true
        ));
        assert!(releasable(
            &Release {
                authority: "donor deed",
                evidence: Some("site report")
            },
            true
        ));
    }
}
