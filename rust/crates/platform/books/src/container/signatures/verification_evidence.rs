//! A later check of a signature, by the verification owner: when it was checked and what it found. Historical signing
//! and today's verification are different records.

use crate::contracts::Outcome;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verification {
    pub signature_reference: String,
    pub checked_at: String,
    pub result: Outcome<()>,
}

pub fn verified_now(verification: &Verification) -> bool {
    verification.result.is_qualified()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_qualified_check_verifies() {
        let check = Verification {
            signature_reference: "r".into(),
            checked_at: "t".into(),
            result: Outcome::Unavailable("offline".into()),
        };
        assert!(!verified_now(&check));
    }
}
