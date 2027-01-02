//! Each link checked against the records it joins. A link whose ends are not both in the records is reported, not dropped.

use crate::transaction_trace::trace_graph::Edge;

pub fn dangling(edges: &[Edge], exists: impl Fn(&str) -> bool) -> Vec<&Edge> {
    edges
        .iter()
        .filter(|edge| !exists(&edge.from) || !exists(&edge.to))
        .collect()
}
