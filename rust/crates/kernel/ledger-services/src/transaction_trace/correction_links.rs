//! An entry and the entries that correct it, in the order they were recorded. A proposed correction that was never posted is not a link.

use crate::transaction_trace::trace_graph::{Edge, EdgeKind};

pub fn corrected(original: &str, posted_corrections: &[(String, String)]) -> Vec<Edge> {
    posted_corrections
        .iter()
        .filter(|(_, of)| of == original)
        .map(|(by, _)| Edge {
            from: original.into(),
            to: by.clone(),
            kind: EdgeKind::Corrected,
            why: "a posted correction names it".into(),
        })
        .collect()
}
