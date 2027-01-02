//! Undoing a setup that stopped part way: the steps with receipts are undone newest first, for this Book only. A step
//! without a receipt was not recorded, so there is nothing of it to undo.

use super::checkpoints::Checkpoint;
use crate::foundation::identity::BookId;

pub fn undo_order(book: &BookId, made: &[Checkpoint]) -> Vec<String> {
    made.iter()
        .rev()
        .filter(|checkpoint| &checkpoint.book == book && !checkpoint.receipt.is_empty())
        .map(|checkpoint| checkpoint.step.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_runs_newest_first_for_this_book() {
        let book = BookId::parse("b").unwrap();
        let point = |step: &str| Checkpoint {
            book: book.clone(),
            step: step.into(),
            receipt: "r".into(),
        };
        assert_eq!(undo_order(&book, &[point("a"), point("b")]), ["b", "a"]);
    }
}
