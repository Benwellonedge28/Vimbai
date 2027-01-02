//! Investigating suspense: the case timeline, candidate explanations and the evidence still missing are kept. A candidate
//! explanation authorises no posting, and two conflicting candidates both stay open.

pub struct Case {
    pub timeline: Vec<String>,
    pub candidates: Vec<String>,
    pub evidence_outcome: Option<String>,
}

pub fn resolved(case: &Case) -> Option<&str> {
    case.evidence_outcome.as_deref()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidates_are_not_a_resolution() {
        let case = Case {
            timeline: vec!["opened".into()],
            candidates: vec!["supplier refund".into(), "duplicate receipt".into()],
            evidence_outcome: None,
        };
        assert_eq!(resolved(&case), None);
        assert_eq!(case.candidates.len(), 2);
    }
}
