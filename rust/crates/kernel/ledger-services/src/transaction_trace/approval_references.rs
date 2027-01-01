//! The approvals behind a transaction, by who gave them and the revision approved. An old approval is evidence; it grants nothing now.

use crate::transaction_trace::trace_graph::{Edge, EdgeKind};

pub fn approved(document: &str, approvals: &[(String, u64)]) -> Vec<Edge> {
    approvals
        .iter()
        .map(|(by, revision)| Edge {
            from: document.into(),
            to: by.clone(),
            kind: EdgeKind::Approved,
            why: format!("approved revision {revision}"),
        })
        .collect()
}
