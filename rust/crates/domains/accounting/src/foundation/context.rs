//! The context of one accounting decision: the Book, its owner, the period, the currency and the policy editions, bound
//! together.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionContext {
    pub book: String,
    pub owner: String,
    pub period: String,
    pub currency: String,
    pub policy_editions: Vec<(String, u32)>,
}

impl DecisionContext {
    pub fn same_basis(&self, other: &DecisionContext) -> bool {
        self.book == other.book
            && self.currency == other.currency
            && self.policy_editions == other.policy_editions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_different_policy_edition_is_a_different_basis() {
        let first = DecisionContext {
            book: "b".into(),
            owner: "o".into(),
            period: "2027-01".into(),
            currency: "USD".into(),
            policy_editions: vec![("rev".into(), 1)],
        };
        let second = DecisionContext {
            policy_editions: vec![("rev".into(), 2)],
            ..first.clone()
        };
        assert!(!first.same_basis(&second));
    }
}
