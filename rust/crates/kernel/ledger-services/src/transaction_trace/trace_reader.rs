//! Links read for the caller's Book only. A link to another Book is left out and counted, without naming what is there.

use crate::transaction_trace::trace_graph::Edge;

pub fn visible(links: &[Edge], in_book: impl Fn(&str) -> bool) -> (Vec<Edge>, usize) {
    let shown: Vec<Edge> = links
        .iter()
        .filter(|edge| in_book(&edge.from) && in_book(&edge.to))
        .cloned()
        .collect();
    let hidden = links.len() - shown.len();
    (shown, hidden)
}
