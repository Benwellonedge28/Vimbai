//! A document settled by a payment: linked only when the payment's allocation names the document.

use crate::transaction_trace::trace_graph::{Edge, EdgeKind};

pub fn settled(document: &str, allocations: &[(String, String)]) -> Vec<Edge> {
    allocations
        .iter()
        .filter(|(_, to)| to == document)
        .map(|(payment, _)| Edge {
            from: document.into(),
            to: payment.clone(),
            kind: EdgeKind::Settled,
            why: "the payment is allocated to it".into(),
        })
        .collect()
}
