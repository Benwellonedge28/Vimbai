//! A thing's history by its owner, its id and the revision seen, never by what it is called today.

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HistoryRef {
    pub owner: String,
    pub id: String,
    pub revision: u64,
}
