//! The recovery coordinator: work resumes from durable receipts and the original operation keys. When the outcome cannot
//! be known, the work stays blocked for review.

#[derive(Debug, PartialEq, Eq)]
pub enum Resume {
    AlreadyDone(String),
    Continue,
    BlockedForReview,
}

pub fn resume(receipt: Option<&str>, outcome_knowable: bool, sent: bool) -> Resume {
    match (receipt, sent, outcome_knowable) {
        (Some(receipt), _, _) => Resume::AlreadyDone(receipt.into()),
        (None, false, _) => Resume::Continue,
        (None, true, true) => Resume::Continue,
        (None, true, false) => Resume::BlockedForReview,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknowable_outcome_blocks() {
        assert_eq!(
            resume(Some("r-1"), false, true),
            Resume::AlreadyDone("r-1".into())
        );
        assert_eq!(resume(None, false, true), Resume::BlockedForReview);
        assert_eq!(resume(None, true, false), Resume::Continue);
    }
}
