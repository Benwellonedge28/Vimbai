//! Disclosure compliance: each required disclosure is matched to accepted evidence and the presentation cut. Evaluating
//! it does not mean it was sent, filed or approved.

#[derive(Debug, PartialEq, Eq)]
pub struct DisclosureStatus {
    pub matched: bool,
    pub submitted: Option<String>,
}

pub fn status(
    required: &str,
    accepted_evidence: &[(&str, &str)],
    cut: &str,
    submission_receipt: Option<&str>,
) -> DisclosureStatus {
    DisclosureStatus {
        matched: accepted_evidence
            .iter()
            .any(|(id, evidence_cut)| *id == required && *evidence_cut == cut),
        submitted: submission_receipt.map(str::to_owned),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matched_is_not_submitted() {
        let result = status("leases", &[("leases", "2027-01-31")], "2027-01-31", None);
        assert!(result.matched);
        assert_eq!(result.submitted, None);
        assert!(!status("leases", &[("leases", "2026-12-31")], "2027-01-31", None).matched);
    }
}
