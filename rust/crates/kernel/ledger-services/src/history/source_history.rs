//! Where each event came from, by its source and the source's edition at the time.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sourced {
    pub source: String,
    pub edition: u64,
    pub event: String,
}
