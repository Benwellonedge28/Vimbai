//! The two sides of a reconciliation, each at its own cut, paired under a stated rule, with the mapping edition used.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paired {
    pub left_cut: u64,
    pub right_cut: u64,
    pub mapping_edition: u64,
}
