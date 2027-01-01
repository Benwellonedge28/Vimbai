//! Which facts of an entry are committed, by format. Facts outside the list, such as a colour or a note's layout, can change without
//! changing what the entry means; facts on it never can.

pub const COMMITTED_UNDER_FORMAT_ONE: [&str; 11] = [
    "id",
    "operation",
    "effective",
    "recorded_at",
    "description",
    "reference",
    "source_module",
    "reverses",
    "policy_revision",
    "lines",
    "status",
];

pub fn is_committed(field: &str) -> bool {
    COMMITTED_UNDER_FORMAT_ONE.contains(&field)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_committed_facts_are_the_format_one_entry_fields_and_nothing_else() {
        assert!(is_committed("status"));
        assert!(is_committed("lines"));
        assert!(!is_committed("colour"));
        assert_eq!(COMMITTED_UNDER_FORMAT_ONE.len(), 11);
    }
}
