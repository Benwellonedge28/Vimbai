//! A backup is complete for its scope when it has the Book's type history, its ownership reference and evidence for
//! each component in scope.

pub fn complete(
    has_type_history: bool,
    has_owner_ref: bool,
    components_in_scope: &[&str],
    evidenced: &[&str],
) -> bool {
    has_type_history
        && has_owner_ref
        && components_in_scope
            .iter()
            .all(|component| evidenced.contains(component))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_part_is_needed() {
        assert!(complete(true, true, &["ledger"], &["ledger"]));
        assert!(!complete(false, true, &["ledger"], &["ledger"]));
        assert!(!complete(true, true, &["ledger", "documents"], &["ledger"]));
    }
}
