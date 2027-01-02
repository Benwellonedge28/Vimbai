//! Finishing a full restore. The receipt says whether the Book is still isolated or now active; it becomes active only
//! when its history is verified and current authority is settled.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Receipt {
    Isolated,
    Active,
}

pub fn finish(history_verified: bool, authority_settled: bool) -> Receipt {
    if history_verified && authority_settled {
        Receipt::Active
    } else {
        Receipt::Isolated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restore_stays_isolated_until_both_are_settled() {
        assert_eq!(finish(true, false), Receipt::Isolated);
        assert_eq!(finish(true, true), Receipt::Active);
    }
}
