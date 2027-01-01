//! The snapshot a read expected and the one the store says it read, both kept. A store's snapshot identity is its own; nothing here
//! makes one up from a clock.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotContext {
    pub expected: Option<String>,
    pub observed: Option<String>,
}

impl SnapshotContext {
    pub fn mismatch(&self) -> bool {
        matches!((&self.expected, &self.observed), (Some(a), Some(b)) if a != b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expected_c7_and_observed_c6_are_both_kept_and_named_a_mismatch() {
        let context = SnapshotContext {
            expected: Some("C7".into()),
            observed: Some("C6".into()),
        };
        assert!(context.mismatch());
        assert_eq!(context.expected.as_deref(), Some("C7"));
        assert_eq!(context.observed.as_deref(), Some("C6"));
    }
}
