//! The record of a lifecycle decision: which Book, its parent where it has one, who decided and what. Kept exactly; a
//! later decision is a new record, never an edit of this one.

use crate::foundation::identity::BookId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub book: BookId,
    pub parent: Option<BookId>,
    pub decided_by: String,
    pub action: String,
    pub decided_at: String,
}

/// The decisions with a new one added at the end. Nothing earlier is changed.
pub fn append(history: &[Decision], next: Decision) -> Vec<Decision> {
    let mut kept = history.to_vec();
    kept.push(next);
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_decision_keeps_the_earlier_one() {
        let one = Decision {
            book: BookId::parse("b").unwrap(),
            parent: BookId::parse("p").ok(),
            decided_by: "rudo".into(),
            action: "close".into(),
            decided_at: "2027-01-02".into(),
        };
        let two = Decision {
            action: "reopen".into(),
            ..one.clone()
        };
        let history = append(&append(&[], one.clone()), two);
        assert_eq!(history[0], one);
        assert_eq!(history.len(), 2);
    }
}
