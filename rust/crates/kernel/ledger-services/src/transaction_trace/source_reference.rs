//! The system and event a transaction came from, with that event's revision. An imported alias does not make a trace's root.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceRef {
    pub system: String,
    pub event: String,
    pub revision: u64,
}
