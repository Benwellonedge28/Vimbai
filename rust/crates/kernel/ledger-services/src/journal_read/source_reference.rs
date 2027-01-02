//! Where an entry came from: the module that wrote it and that module's own reference. It says where to look; it proves neither that
//! the entry was posted nor that money moved.

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceRef {
    pub module: String,
    pub reference: String,
}

impl SourceRef {
    /// A source reference is evidence of origin only.
    pub fn proves_posting(&self) -> bool {
        false
    }
}
