//! The backup policy: copies keep their original ids, cut-off time and metadata, and a restore from one stays staged
//! and read-only until someone is separately authorised. A copy never brings back a role that was revoked.

use std::collections::BTreeSet;

/// Roles a restore may bring back: those the copy had that are still held today.
pub fn roles_after_restore(
    in_copy: &BTreeSet<String>,
    held_now: &BTreeSet<String>,
) -> BTreeSet<String> {
    in_copy.intersection(held_now).cloned().collect()
}

/// Whether a copy keeps what it was taken with.
pub fn keeps_original(
    original_ids: &[String],
    copy_ids: &[String],
    cutoff: &str,
    copy_cutoff: &str,
) -> bool {
    original_ids == copy_ids && cutoff == copy_cutoff
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_revoked_role_does_not_come_back() {
        let in_copy: BTreeSet<String> = ["rudo:owner".into(), "tariro:editor".into()].into();
        let now: BTreeSet<String> = ["rudo:owner".into()].into();
        assert_eq!(roles_after_restore(&in_copy, &now), now);
        assert!(keeps_original(
            &["a".into()],
            &["a".into()],
            "2027-01-01T00:00Z",
            "2027-01-01T00:00Z"
        ));
        assert!(!keeps_original(&["a".into()], &["b".into()], "t", "t"));
    }
}
