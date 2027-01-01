//! Whether an all-or-none group may go ahead: every member passed and none is missing. The answer is yes or the reasons not; nothing is
//! applied here.

use crate::foundation::errors::LedgerError;

#[derive(Debug, PartialEq, Eq)]
pub enum GroupEligibility {
    Eligible,
    Blocked {
        failed: Vec<usize>,
        missing: Vec<String>,
    },
}

pub fn eligibility(results: &[Result<(), LedgerError>], missing: Vec<String>) -> GroupEligibility {
    let failed: Vec<usize> = results
        .iter()
        .enumerate()
        .filter(|(_, one)| one.is_err())
        .map(|(at, _)| at)
        .collect();
    if failed.is_empty() && missing.is_empty() {
        GroupEligibility::Eligible
    } else {
        GroupEligibility::Blocked { failed, missing }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_failed_or_missing_member_blocks_the_group() {
        assert_eq!(
            eligibility(&[Ok(()), Ok(())], Vec::new()),
            GroupEligibility::Eligible
        );
        assert_eq!(
            eligibility(&[Ok(()), Err(LedgerError::NoDay)], Vec::new()),
            GroupEligibility::Blocked {
                failed: vec![1],
                missing: Vec::new()
            }
        );
        assert_eq!(
            eligibility(&[Ok(())], vec!["e2".into()]),
            GroupEligibility::Blocked {
                failed: Vec::new(),
                missing: vec!["e2".into()]
            }
        );
    }
}
