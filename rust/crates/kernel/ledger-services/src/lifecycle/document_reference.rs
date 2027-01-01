//! A document by its Book and id. Its kind says nothing about whether it was paid or posted.

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DocumentRef {
    pub book: String,
    pub id: String,
    pub kind: String,
}
