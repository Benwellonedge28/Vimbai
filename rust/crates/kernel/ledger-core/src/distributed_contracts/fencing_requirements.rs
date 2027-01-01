//! A writer in a split system commits only while it holds the current fence for that Book, checked at commit. A fence recorded when the
//! work was prepared is a label, not the right to write now.

use crate::concurrency_contracts::fencing::check_fence;
use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriterFence {
    pub book: String,
    pub operation: String,
    pub fence: u64,
}

pub fn may_commit(writer: &WriterFence, book: &str, current_fence: u64) -> Result<(), LedgerError> {
    if writer.book != book {
        return Err(LedgerError::ScopeMismatch {
            expected: book.to_owned(),
            found: writer.book.clone(),
        });
    }
    check_fence(writer.fence, current_fence)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fence_from_preparation_does_not_survive_a_new_writer() {
        let writer = WriterFence {
            book: "b".into(),
            operation: "op".into(),
            fence: 4,
        };
        assert!(may_commit(&writer, "b", 4).is_ok());
        assert!(may_commit(&writer, "b", 5).is_err());
        assert!(may_commit(&writer, "c", 4).is_err());
    }
}
