//! Whether a record is eligible to be disposed of: its retention period under an applied policy has passed and no legal
//! hold covers it.

use super::legal_hold_reference::{holds, LegalHold};
use super::policy_reference::RetentionReference;

pub fn eligible(
    policy: Option<&RetentionReference>,
    kept_since_year: i32,
    year: i32,
    record: &str,
    legal_holds: &[LegalHold],
) -> bool {
    matches!(policy, Some(policy) if policy.applied && year - kept_since_year >= policy.years)
        && !holds(legal_holds, record)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hold_or_a_missing_policy_blocks_disposal() {
        let policy = RetentionReference {
            policy: "p".into(),
            edition: 1,
            years: 7,
            applied: true,
        };
        assert!(eligible(Some(&policy), 2010, 2027, "r1", &[]));
        assert!(!eligible(None, 2010, 2027, "r1", &[]));
        let hold = LegalHold {
            reference: "court".into(),
            covers: vec!["*".into()],
            released: false,
        };
        assert!(!eligible(Some(&policy), 2010, 2027, "r1", &[hold]));
    }
}
