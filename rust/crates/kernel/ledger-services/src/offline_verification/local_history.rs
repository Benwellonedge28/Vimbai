//! A device's history: the stretch the ledger confirmed, then its own unconfirmed work after it.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalHistory {
    pub confirmed_through: u64,
    pub provisional: Vec<String>,
}
