//! What must hold when a posting commits: the accounts, the period and the authority it was prepared with are all still at the editions
//! read, and each is checked on its own. An unknown edition is a failed precondition.

use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostingPreconditions {
    pub accounts: Option<u64>,
    pub period: Option<u64>,
    pub authority: Option<u64>,
}

pub fn failed_preconditions(
    read: &PostingPreconditions,
    now: &PostingPreconditions,
) -> Vec<&'static str> {
    let mut failed = Vec::new();
    for (name, then, current) in [
        ("accounts", read.accounts, now.accounts),
        ("period", read.period, now.period),
        ("authority", read.authority, now.authority),
    ] {
        if then.is_none() || then != current {
            failed.push(name);
        }
    }
    failed
}

pub fn check(read: &PostingPreconditions, now: &PostingPreconditions) -> Result<(), LedgerError> {
    if failed_preconditions(read, now).is_empty() {
        Ok(())
    } else {
        Err(LedgerError::IncomparableCut)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_precondition_is_named_and_an_unknown_one_fails() {
        let read = PostingPreconditions {
            accounts: Some(3),
            period: Some(1),
            authority: None,
        };
        let now = PostingPreconditions {
            accounts: Some(4),
            period: Some(1),
            authority: None,
        };
        assert_eq!(
            failed_preconditions(&read, &now),
            vec!["accounts", "authority"]
        );
        assert!(check(&read, &now).is_err());
    }
}
