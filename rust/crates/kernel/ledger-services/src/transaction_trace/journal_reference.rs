//! The entry a document posted, taken from the ledger's receipt. A document marked posted without one has no entry to link.

use crate::transaction_trace::trace_graph::{Edge, EdgeKind};

pub fn posted(document: &str, receipt_entry: Option<&str>) -> Option<Edge> {
    receipt_entry.map(|entry| Edge {
        from: document.into(),
        to: entry.into(),
        kind: EdgeKind::Posted,
        why: "the ledger's receipt".into(),
    })
}
