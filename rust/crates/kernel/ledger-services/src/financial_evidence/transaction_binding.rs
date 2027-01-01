//! Evidence tied to a transaction, the entry it posted and the operation that posted it. The three must name each other.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransactionBinding {
    pub transaction: String,
    pub entry: String,
    pub operation: String,
}

impl TransactionBinding {
    pub fn agrees(&self, entry_transaction: Option<&str>) -> bool {
        entry_transaction == Some(self.transaction.as_str())
    }
}
