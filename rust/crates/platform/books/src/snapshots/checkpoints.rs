//! Checkpoints a restore can return to. Going back to a checkpoint brings back data, never a write access that has been
//! revoked since.

use std::collections::BTreeSet;

pub fn writers_after_return(
    at_checkpoint: &BTreeSet<String>,
    current: &BTreeSet<String>,
) -> BTreeSet<String> {
    at_checkpoint.intersection(current).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_checkpoint_does_not_restore_a_revoked_writer() {
        let then: BTreeSet<String> = ["rudo".into(), "tariro".into()].into();
        let now: BTreeSet<String> = ["rudo".into()].into();
        assert_eq!(writers_after_return(&then, &now), now);
    }
}
