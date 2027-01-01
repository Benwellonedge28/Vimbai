//! A snapshot by the id the store gave it, its namespace and generation. Two snapshots at the same position are not the same snapshot.

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SnapshotRef {
    pub id: String,
    pub namespace: String,
    pub generation: u64,
    pub position: u64,
}
