//! Where evidence came from and when it was observed, kept apart from when it reached us.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceProvenance {
    pub owner: String,
    pub book: String,
    pub edition: u64,
    pub channel: String,
    pub observed: String,
    pub received: String,
}
