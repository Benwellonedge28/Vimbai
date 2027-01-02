//! Projections: read models built from pinned facts and the verified posting cut. They can be thrown away and rebuilt,
//! and they never replace the journals as a source.

pub mod checkpoints;
pub mod coordinator;
pub mod historical_rebuild;
pub mod incremental_updates;
pub mod invalidation;
pub mod reconciliation;

/// A projection can be dropped; the journals it came from cannot be read back out of it.
pub fn is_source_of_truth() -> bool {
    false
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_projection_is_not_a_source() {
        assert!(!super::is_source_of_truth());
    }
}
