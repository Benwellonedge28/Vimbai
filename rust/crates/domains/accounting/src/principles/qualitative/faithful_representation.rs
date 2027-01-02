//! Faithful representation: missing evidence, material uncertainty and significant classification choices are shown.
//! A trial balance that balances does not prove the picture is complete.

pub struct Review {
    pub balanced: bool,
    pub missing_evidence: Vec<String>,
    pub uncertainties: Vec<String>,
    pub significant_choices: Vec<String>,
}

pub fn complete(review: &Review) -> bool {
    review.balanced && review.missing_evidence.is_empty()
}

pub fn flags(review: &Review) -> Vec<String> {
    review
        .missing_evidence
        .iter()
        .chain(&review.uncertainties)
        .chain(&review.significant_choices)
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balancing_is_not_completeness() {
        let review = Review {
            balanced: true,
            missing_evidence: vec!["bank statement".into()],
            uncertainties: vec![],
            significant_choices: vec!["lease term".into()],
        };
        assert!(!complete(&review));
        assert_eq!(flags(&review).len(), 2);
    }
}
