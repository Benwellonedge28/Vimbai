//! A snapshot built on an earlier one with only the changes since. Changes after the last known sequence are unknown;
//! the snapshot says so and does not start a sync to find them.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Increment {
    pub base_sequence: i64,
    pub through_sequence: i64,
    /// Whether the store may hold changes past `through_sequence` that this increment did not see.
    pub later_unknown: bool,
}

pub fn increment(base_sequence: i64, changes: &[i64], store_may_have_more: bool) -> Increment {
    let through = changes
        .iter()
        .copied()
        .filter(|seq| *seq > base_sequence)
        .max()
        .unwrap_or(base_sequence);
    Increment {
        base_sequence,
        through_sequence: through,
        later_unknown: store_may_have_more,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_came_after_is_marked_unknown() {
        let step = increment(40, &[38, 41, 44], true);
        assert_eq!(step.through_sequence, 44);
        assert!(step.later_unknown);
        assert_eq!(increment(40, &[], false).through_sequence, 40);
    }
}
