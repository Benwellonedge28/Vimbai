//! Transactions related by a recorded link, each with the reason. Two transactions on the same day for the same amount are not related
//! for that.

use crate::transaction_trace::trace_graph::{Edge, EdgeKind};

pub fn related(from: &str, to: &str, reason: &str) -> Option<Edge> {
    (!reason.trim().is_empty()).then(|| Edge {
        from: from.into(),
        to: to.into(),
        kind: EdgeKind::Related,
        why: reason.to_owned(),
    })
}
