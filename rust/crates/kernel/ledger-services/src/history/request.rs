//! A history asked for: of what, up to which recorded cut, and which line of it: as recorded, or as later corrected.

use crate::history::history_reference::HistoryRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Timeline {
    AsRecorded,
    WithCorrections,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryRequest {
    pub of: HistoryRef,
    pub up_to: Option<String>,
    pub timeline: Timeline,
}
