//! How far a projection trails its source, in positions, or unknown when either end is not known.

pub fn behind(source_head: Option<u64>, watermark: Option<u64>) -> Option<u64> {
    Some(source_head?.saturating_sub(watermark?))
}
