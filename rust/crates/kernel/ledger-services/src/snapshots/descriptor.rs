//! What a snapshot covers and what isolation it claims, apart from the cut it was actually taken at.

use crate::snapshots::consistency_level::Level;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Descriptor {
    pub book: String,
    pub claimed: Level,
    pub retained_for: Option<String>,
}
