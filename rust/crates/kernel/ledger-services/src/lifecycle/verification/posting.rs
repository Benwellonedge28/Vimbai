//! A posted document has a receipt for its Book, for the amount approved.

use vimbai_common::Money;

use crate::lifecycle::posting_receipt::Receipt;

pub fn matches(receipt: &Receipt, book: &str, approved: &Money) -> bool {
    receipt.for_book(book) && receipt.amount == *approved
}
