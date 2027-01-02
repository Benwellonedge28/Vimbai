//! Estimates: each carries its basis, sensitivity and revision history. A change in an estimate is kept apart from the
//! correction of an error.

#[derive(Debug, PartialEq, Eq)]
pub enum Change {
    EstimateRevision,
    ErrorCorrection,
}

pub fn classify(
    new_information_arose_after: bool,
    information_existed_and_was_misused: bool,
) -> Change {
    if information_existed_and_was_misused && !new_information_arose_after {
        Change::ErrorCorrection
    } else {
        Change::EstimateRevision
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_information_revises_an_estimate() {
        assert_eq!(classify(true, false), Change::EstimateRevision);
        assert_eq!(classify(false, true), Change::ErrorCorrection);
    }
}
