//! Two policies a read can involve, kept apart: the policy the facts were recorded under, which history keeps, and the present
//! permission to look at them, which the caller's own check decides now.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyContext {
    /// The edition of the policy the facts were recorded under.
    pub historic: u32,
    /// What the present check said; `None` when it has not been asked.
    pub present_review: Option<bool>,
}

impl PolicyContext {
    /// Whether the facts may be shown now. A historic policy says nothing about that.
    pub fn may_show(&self) -> bool {
        self.present_review == Some(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_historic_policy_with_two_present_reviews_keeps_both() {
        let one = PolicyContext {
            historic: 3,
            present_review: Some(true),
        };
        let two = PolicyContext {
            historic: 3,
            present_review: None,
        };
        assert_ne!(one, two);
        assert!(one.may_show() && !two.may_show());
    }
}
