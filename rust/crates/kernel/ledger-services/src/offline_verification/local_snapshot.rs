//! A device's copy by its generation and the cut it was taken at. A restored copy starts with no permission assumed.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalSnapshot {
    pub generation: u64,
    pub cut: u64,
    pub restored: bool,
}
