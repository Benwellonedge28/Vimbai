//! Cash approvals: the scoped decision that applies is checked against the exact cash event and its revision before
//! anything is submitted.

pub fn approved(decision_event: &str, decision_revision: u32, event: &str, revision: u32) -> bool {
    decision_event == event && decision_revision == revision
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_approval_covers_one_revision_of_one_event() {
        assert!(approved("pay-7", 2, "pay-7", 2));
        assert!(!approved("pay-7", 2, "pay-7", 3));
    }
}
