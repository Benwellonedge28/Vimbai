//! A restore by the snapshot it came from, the copy it made and the Book.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryRef {
    pub snapshot: String,
    pub target: String,
    pub book: String,
    pub operation: String,
}
