//! The approval of a correction, for the original, kind and revision it names. An approved correction never posted stays approved,
//! not applied.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApprovedCorrection {
    pub original: String,
    pub revision: u64,
    pub by: String,
    pub posted_as: Option<String>,
}
