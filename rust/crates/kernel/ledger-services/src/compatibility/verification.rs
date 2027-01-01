//! The older services still answer as they did: their shipped behaviours, checked.

#[cfg(test)]
mod tests {
    use crate::compatibility::legacy_state_machine::allowed_from;
    use crate::compatibility::legacy_tolerances::ReconciliationPolicy;

    #[test]
    fn the_shipped_map_and_tolerance_still_hold() {
        assert_eq!(
            allowed_from("pending_approval"),
            ["approved", "draft", "cancelled"]
        );
        assert!(allowed_from("archived").is_empty());
        assert!(!ReconciliationPolicy::shipped().inclusive);
    }
}
