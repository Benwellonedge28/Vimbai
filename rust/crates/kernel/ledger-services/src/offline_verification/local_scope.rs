//! What a device holds of a Book, and the permission it last knew. Holding records offline is not permission to read them later.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalScope {
    pub book: String,
    pub permission_as_of: String,
}
