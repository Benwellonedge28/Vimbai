//! The recorded span a package covers, first and last, and any gap known in it.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryManifest {
    pub first: u64,
    pub last: u64,
    pub gaps: Vec<(u64, u64)>,
}
