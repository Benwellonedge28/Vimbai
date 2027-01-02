//! Keeping snapshots. An incomplete new snapshot does not replace the previous complete one, and gives nobody wider
//! access than that one did.

pub fn keep_previous(new_complete: bool) -> bool {
    !new_complete
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_incomplete_snapshot_keeps_the_previous_one() {
        assert!(keep_previous(false));
        assert!(!keep_previous(true));
    }
}
