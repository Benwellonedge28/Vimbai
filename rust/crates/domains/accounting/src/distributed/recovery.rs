//! Recovery (DISTRIBUTED-RECOVERY): interrupted work resumes by asking the ledger whether the operation's receipt
//! exists. A crash after the commit and before the acknowledgement finds the receipt and posts nothing again.

#[derive(Debug, PartialEq, Eq)]
pub enum Resume {
    AlreadyCommitted(String),
    Resubmit(String),
}

pub fn resume(operation: &str, find_receipt: impl Fn(&str) -> Option<String>) -> Resume {
    match find_receipt(operation) {
        Some(receipt) => Resume::AlreadyCommitted(receipt),
        None => Resume::Resubmit(operation.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crash_after_commit_does_not_repost() {
        assert_eq!(
            resume("op-1", |_| Some("r-1".into())),
            Resume::AlreadyCommitted("r-1".into())
        );
        assert_eq!(resume("op-2", |_| None), Resume::Resubmit("op-2".into()));
    }
}
