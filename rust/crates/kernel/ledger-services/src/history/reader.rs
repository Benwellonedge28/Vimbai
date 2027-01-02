//! Revisions of a thing read up to a recorded cut. Each is returned as recorded; none later than the cut is seen.

use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Revision {
    pub position: u64,
    pub recorded: String,
    pub value: Value,
}

pub fn up_to<'a>(revisions: &'a [Revision], cut: Option<&str>) -> Vec<&'a Revision> {
    let mut found: Vec<&Revision> = revisions
        .iter()
        .filter(|revision| cut.is_none_or(|last| revision.recorded.as_str() <= last))
        .collect();
    found.sort_by_key(|revision| revision.position);
    found
}
