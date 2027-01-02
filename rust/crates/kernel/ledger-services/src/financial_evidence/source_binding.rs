//! Evidence tied to the source event it was captured from, by the event's id and revision, in the caller's Book.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceBinding {
    pub book: String,
    pub event: String,
    pub revision: u64,
}
