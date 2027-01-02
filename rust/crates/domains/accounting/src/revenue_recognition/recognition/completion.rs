//! Completion: an obligation is complete only on verified satisfaction and evidence of what remains. Progress reported by a
//! producer is not final acceptance.

pub fn complete(
    verified_satisfaction: bool,
    remaining_evidence: bool,
    _reported_progress_full: bool,
) -> bool {
    verified_satisfaction && remaining_evidence
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reported_progress_is_not_acceptance() {
        assert!(!complete(false, true, true));
        assert!(complete(true, true, false));
    }
}
