//! Which copy holds the authoritative record, and in which epoch. Holding a copy does not make a copy authoritative.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Authority {
    pub owner: String,
    pub epoch: u64,
}
