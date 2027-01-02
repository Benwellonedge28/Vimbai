//! The cut a package was taken at, and the namespace its positions belong to.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotManifest {
    pub namespace: String,
    pub cut: u64,
}
