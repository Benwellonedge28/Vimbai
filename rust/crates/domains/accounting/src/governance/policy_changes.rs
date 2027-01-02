//! Governance of policy changes: the reviewed scope of the effect, the amendment and the original version are recorded
//! before activation. A review for another revision leaves this one unresolved.

pub fn ready(reviewed_revision: Option<u32>, revision: u32, effect_scope_reviewed: bool) -> bool {
    reviewed_revision == Some(revision) && effect_scope_reviewed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_review_of_another_revision_does_not_count() {
        assert!(!ready(Some(2), 3, true));
        assert!(ready(Some(3), 3, true));
    }
}
