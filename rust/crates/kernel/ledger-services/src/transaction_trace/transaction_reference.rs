//! Where a trace starts: a transaction of a kind in a Book, by its own id. A name another system uses for it is kept apart.

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TransactionRef {
    pub book: String,
    pub kind: String,
    pub id: String,
}
