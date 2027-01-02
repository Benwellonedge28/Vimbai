//! Restoring a snapshot brings back data. Write access someone lost after the snapshot was taken stays lost.

use std::collections::BTreeSet;

use crate::snapshots::checkpoints::writers_after_return;

pub fn writers_after_restore(
    in_snapshot: &BTreeSet<String>,
    current: &BTreeSet<String>,
) -> BTreeSet<String> {
    writers_after_return(in_snapshot, current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_revoked_writer_stays_revoked() {
        let then: BTreeSet<String> = ["rudo".into(), "tariro".into()].into();
        let now: BTreeSet<String> = ["rudo".into()].into();
        assert!(!writers_after_restore(&then, &now).contains("tariro"));
    }
}
