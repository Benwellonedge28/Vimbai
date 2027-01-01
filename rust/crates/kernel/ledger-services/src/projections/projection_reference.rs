//! A projection by its name, generation and partition. A new generation starts its own cursor.

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProjectionRef {
    pub name: String,
    pub generation: u64,
    pub partition: String,
}
