//! The backup policy at an edition: which components a backup may cover. It is not the same as one backup having
//! covered them.

use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupPolicy {
    pub edition: u32,
    pub allowed: BTreeSet<String>,
}

/// Components a definition asks for that the policy does not allow.
pub fn disallowed(policy: &BackupPolicy, wanted: &[String]) -> Vec<String> {
    wanted
        .iter()
        .filter(|component| !policy.allowed.contains(*component))
        .cloned()
        .collect()
}

/// Whether one backup covered everything it was meant to: its own parts, not what the policy allows.
pub fn backup_complete(covered: &BTreeSet<String>, wanted: &[String]) -> bool {
    !wanted.is_empty() && wanted.iter().all(|component| covered.contains(component))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowed_coverage_is_not_a_finished_backup() {
        let policy = BackupPolicy {
            edition: 1,
            allowed: ["ledger".into(), "documents".into()].into(),
        };
        let wanted = vec!["ledger".to_string(), "documents".to_string()];
        assert!(disallowed(&policy, &wanted).is_empty());
        assert!(!backup_complete(&["ledger".to_string()].into(), &wanted));
        assert_eq!(disallowed(&policy, &["payroll".to_string()]), ["payroll"]);
    }
}
