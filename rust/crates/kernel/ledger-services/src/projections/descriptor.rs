//! What a projection is made from and how: its sources, its transform edition and its schema, whether or not it is ready.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Descriptor {
    pub name: String,
    pub sources: Vec<String>,
    pub transform: u64,
    pub schema: u64,
}
