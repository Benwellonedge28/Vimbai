//! The ledger's receipt for a posting: the Book, the entry and its amount. Only a receipt for this document's Book counts.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub book: String,
    pub entry: String,
    pub amount: Money,
}

impl Receipt {
    pub fn for_book(&self, book: &str) -> bool {
        self.book == book && !self.entry.is_empty()
    }
}
