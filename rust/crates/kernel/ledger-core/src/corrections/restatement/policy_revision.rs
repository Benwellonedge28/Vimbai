//! The policy revision a restatement was made under, recorded with it. Reading a restatement never substitutes today's policy.

use crate::foundation::errors::LedgerError;

pub fn revision_of(recorded: Option<u32>) -> Result<u32, LedgerError> {
    recorded.ok_or(LedgerError::Unreadable {
        what: "the policy revision a restatement was made under",
        said: String::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restatement_without_its_policy_revision_is_refused() {
        assert_eq!(revision_of(Some(3)), Ok(3));
        assert!(revision_of(None).is_err());
    }
}
