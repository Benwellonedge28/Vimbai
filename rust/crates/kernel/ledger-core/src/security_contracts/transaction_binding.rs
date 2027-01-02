//! An approval is for one operation and its exact set of entries. Approval to "post to the ledger" in general approves nothing in
//! particular.

use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approval {
    pub review: String,
    pub operation: String,
    pub entries: BTreeSet<String>,
}

pub fn approves(approval: &Approval, operation: &str, entries: &BTreeSet<String>) -> bool {
    approval.operation == operation && approval.entries == *entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_approval_covers_only_its_own_operation_and_entries() {
        let set = |all: &[&str]| {
            all.iter()
                .map(|one| (*one).to_owned())
                .collect::<BTreeSet<_>>()
        };
        let yes = Approval {
            review: "rv-1".into(),
            operation: "op-1".into(),
            entries: set(&["e1", "e2"]),
        };
        assert!(approves(&yes, "op-1", &set(&["e1", "e2"])));
        assert!(!approves(&yes, "op-1", &set(&["e1", "e2", "e3"])));
        assert!(!approves(&yes, "op-2", &set(&["e1", "e2"])));
    }
}
