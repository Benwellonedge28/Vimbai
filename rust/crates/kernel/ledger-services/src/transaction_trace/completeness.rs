//! How much of a trace was followed: the kinds of link followed and whether the budget cut it short. Running out of links is not the
//! same as having seen them all.

use crate::foundation::completeness::Completeness;
use crate::transaction_trace::trace_graph::TraceGraph;

pub fn of(graph: &TraceGraph, hidden: usize) -> Completeness {
    if graph.unexplored.is_empty() && hidden == 0 {
        Completeness::Complete
    } else {
        Completeness::Partial
    }
}
