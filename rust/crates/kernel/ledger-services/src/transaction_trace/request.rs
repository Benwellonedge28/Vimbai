//! A trace asked for: where it starts, which kinds of link to follow, in which Book and how far. Following more kinds is another trace.

use std::collections::BTreeSet;

use crate::transaction_trace::trace_graph::EdgeKind;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceRequest {
    pub book: String,
    pub roots: Vec<String>,
    pub follow: BTreeSet<EdgeKind>,
    pub budget: usize,
}
