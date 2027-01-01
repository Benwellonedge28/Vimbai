//! Evidence tied to the exact entry the ledger issued, by its id and revision, not by the number shown to people.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalBinding {
    pub entry: String,
    pub revision: String,
    pub cut: u64,
}
