//! Processing status: pending, prepared, submitted, committed and unresolved are separate states. A submission that
//! timed out is unresolved, never aborted.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Pending,
    Prepared,
    Submitted,
    Committed,
    Unresolved,
}

pub fn after_submission(receipt: Option<bool>, timed_out: bool) -> Status {
    match (receipt, timed_out) {
        (Some(true), _) => Status::Committed,
        (Some(false), _) => Status::Prepared,
        (None, true) => Status::Unresolved,
        (None, false) => Status::Submitted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timeout_is_unresolved() {
        assert_eq!(after_submission(None, true), Status::Unresolved);
        assert_eq!(after_submission(Some(true), true), Status::Committed);
        assert_eq!(after_submission(Some(false), false), Status::Prepared);
    }
}
