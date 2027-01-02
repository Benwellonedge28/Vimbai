//! Reconciling the ledger book with Accounting's own state: outcomes the owner has proven are compared with what
//! Accounting recorded. A reply that never came is not a proven failure.

#[derive(Debug, PartialEq, Eq)]
pub enum OwnerOutcome {
    Committed,
    Refused,
    Unknown,
}

pub fn repair(accounting_state: &str, owner: OwnerOutcome) -> Option<&'static str> {
    match (accounting_state, owner) {
        ("submitted", OwnerOutcome::Committed) => Some("mark posted"),
        ("submitted", OwnerOutcome::Refused) => Some("mark refused"),
        (_, OwnerOutcome::Unknown) => None,
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_reply_changes_nothing() {
        assert_eq!(repair("submitted", OwnerOutcome::Unknown), None);
        assert_eq!(
            repair("submitted", OwnerOutcome::Committed),
            Some("mark posted")
        );
    }
}
