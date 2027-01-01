//! A partition by its id and range under a layout edition.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Partition {
    pub id: String,
    pub layout: u64,
}
