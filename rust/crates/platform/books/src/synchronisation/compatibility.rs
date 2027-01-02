//! Offline rows an older app kept. They are restored as history; a plan or role they mention is not permission to sync.

pub fn may_sync(_row_mentions_plan: bool, authorised_now: bool) -> bool {
    authorised_now
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_row_does_not_authorise_sync() {
        assert!(!may_sync(true, false));
    }
}
