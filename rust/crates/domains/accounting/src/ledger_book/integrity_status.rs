//! Integrity status: arithmetic validation, verification of the immutable record, and the committed outcome from the
//! owner are shown as three separate answers.

#[derive(Debug, PartialEq, Eq)]
pub struct Integrity {
    pub balances: bool,
    pub record_verified: Option<bool>,
    pub committed: Option<bool>,
}

pub fn summary(integrity: &Integrity) -> &'static str {
    match (
        integrity.balances,
        integrity.record_verified,
        integrity.committed,
    ) {
        (true, Some(true), Some(true)) => "verified and committed",
        (false, _, _) => "does not balance",
        (true, _, None) => "commit not yet known",
        _ => "not verified",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balancing_is_one_of_three_checks() {
        assert_eq!(
            summary(&Integrity {
                balances: true,
                record_verified: Some(true),
                committed: None
            }),
            "commit not yet known"
        );
        assert_eq!(
            summary(&Integrity {
                balances: true,
                record_verified: Some(true),
                committed: Some(true)
            }),
            "verified and committed"
        );
    }
}
