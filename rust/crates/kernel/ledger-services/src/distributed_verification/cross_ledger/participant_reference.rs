//! A side of a shared transaction: its ledger, its Book and its role.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Participant {
    pub ledger: String,
    pub book: String,
    pub role: String,
}
