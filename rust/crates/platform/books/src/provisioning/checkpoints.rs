//! The checkpoint after each provisioning step: which Book, which step, with the store's receipt. A retry starts after
//! the last step with a receipt and repeats nothing before it.

use crate::foundation::identity::BookId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checkpoint {
    pub book: BookId,
    pub step: String,
    pub receipt: String,
}

/// The steps still to run, given the plan and the checkpoints for this Book.
pub fn remaining<'a>(plan: &[&'a str], book: &BookId, checkpoints: &[Checkpoint]) -> Vec<&'a str> {
    plan.iter()
        .copied()
        .filter(|step| {
            !checkpoints
                .iter()
                .any(|done| &done.book == book && done.step == *step && !done.receipt.is_empty())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_retry_skips_steps_with_receipts_only() {
        let book = BookId::parse("b").unwrap();
        let done = [
            Checkpoint {
                book: book.clone(),
                step: "record_book".into(),
                receipt: "r1".into(),
            },
            Checkpoint {
                book: book.clone(),
                step: "record_owner".into(),
                receipt: String::new(),
            },
            Checkpoint {
                book: BookId::parse("c").unwrap(),
                step: "settings".into(),
                receipt: "r9".into(),
            },
        ];
        assert_eq!(
            remaining(&["record_book", "record_owner", "settings"], &book, &done),
            ["record_owner", "settings"]
        );
    }
}
