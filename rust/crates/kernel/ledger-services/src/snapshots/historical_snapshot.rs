//! A snapshot of what was known then, kept after the period is restated.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AsKnown {
    pub snapshot: String,
    pub known_by: String,
    pub restated_by: Option<String>,
}
