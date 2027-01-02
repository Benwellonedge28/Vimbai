//! Marking a document posted with the ledger's receipt for its Book. A document already posted is not posted again.

use crate::lifecycle::posting_receipt::Receipt;
use crate::lifecycle::state::State;
use crate::lifecycle::transition::apply;
use crate::lifecycle::transition_result::Outcome;

pub fn confirm(from: State, revision: u64, seen: u64, book: &str, receipt: &Receipt) -> Outcome {
    if from == State::Posted {
        return Outcome::Denied("this document is already posted".into());
    }
    if !receipt.for_book(book) {
        return Outcome::Denied("the receipt is not for this Book".into());
    }
    apply(from, revision, State::Posted, seen, Some(&receipt.entry))
}
