//! The document behind a transaction: its id, kind and revision. Its contents and any link to fetch it are not part of a trace.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceDocument {
    pub id: String,
    pub kind: String,
    pub revision: u64,
}
