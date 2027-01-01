//! A journal entry by its id in its Book, with the revision of its record. Holding a reference is not permission to read it.

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JournalRef {
    pub book: String,
    pub id: String,
    pub revision: String,
}
