//! Protection against rolling a Book back to an older package: the current edition is kept as observed, and an older
//! restore candidate only replaces it on the owner's separate decision.

pub fn edition_after(current: u32, candidate: u32, owner_approved_rollback: bool) -> u32 {
    if candidate < current && !owner_approved_rollback {
        current
    } else {
        candidate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_package_does_not_roll_back_by_itself() {
        assert_eq!(edition_after(5, 3, false), 5);
        assert_eq!(edition_after(5, 3, true), 3);
        assert_eq!(edition_after(5, 6, false), 6);
    }
}
