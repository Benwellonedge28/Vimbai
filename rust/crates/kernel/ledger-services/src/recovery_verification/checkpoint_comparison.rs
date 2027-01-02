//! The copy's last segment follows the source's numbering.

use crate::history::history_segment::Segment;

pub fn same_head(source: &Segment, restored: &Segment) -> bool {
    source.to_position == restored.to_position && source.to_stamp == restored.to_stamp
}
