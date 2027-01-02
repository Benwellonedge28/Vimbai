//! A document's states kept apart from what it posted: a document marked paid has not, by that, posted a payment.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateChange {
    pub at: String,
    pub from: String,
    pub to: String,
    /// The entry the change posted, if it posted one.
    pub posted: Option<String>,
}
