//! Who may see which records of a collection. A member removed since cannot see them again by restoring an old copy of
//! the collection on their device.

use std::collections::BTreeSet;

pub fn visible_to(
    user: &str,
    current_members: &BTreeSet<String>,
    _restored_copy_members: &BTreeSet<String>,
) -> bool {
    current_members.contains(user)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restored_copy_does_not_readmit_a_removed_member() {
        let now: BTreeSet<String> = ["rudo".into()].into();
        let old: BTreeSet<String> = ["rudo".into(), "tariro".into()].into();
        assert!(!visible_to("tariro", &now, &old));
        assert!(visible_to("rudo", &now, &old));
    }
}
