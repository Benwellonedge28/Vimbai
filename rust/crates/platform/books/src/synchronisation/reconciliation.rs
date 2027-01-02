//! Reconciling after a sync: what the server accepted, what it refused and what is still pending, each by operation id.

use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub accepted: BTreeSet<String>,
    pub refused: BTreeSet<String>,
    pub pending: BTreeSet<String>,
}

pub fn reconcile(sent: &[&str], accepted: &[&str], refused: &[&str]) -> Outcome {
    let mut outcome = Outcome::default();
    for operation in sent {
        let target = if accepted.contains(operation) {
            &mut outcome.accepted
        } else if refused.contains(operation) {
            &mut outcome.refused
        } else {
            &mut outcome.pending
        };
        target.insert((*operation).to_owned());
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unanswered_operation_stays_pending() {
        let outcome = reconcile(&["a", "b", "c"], &["a"], &["b"]);
        assert!(outcome.pending.contains("c"));
        assert_eq!(outcome.accepted.len(), 1);
    }
}
