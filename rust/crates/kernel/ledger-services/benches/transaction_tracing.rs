//! What tracing a thousand links costs, and that a repeated link leads to the same transaction. Run with `cargo bench -p vimbai_ledger_services --bench transaction_tracing`.

#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use vimbai_ledger_services::transaction_trace::trace_graph::trace;
use vimbai_ledger_services::transaction_trace::{Edge, EdgeKind};

fn main() {
    let mut links: Vec<Edge> = (0..1000)
        .map(|n| Edge {
            from: format!("t{n}"),
            to: format!("t{}", n + 1),
            kind: EdgeKind::Related,
            why: "recorded".into(),
        })
        .collect();
    links.push(Edge {
        from: "t0".into(),
        to: "t1".into(),
        kind: EdgeKind::Related,
        why: "recorded again".into(),
    });
    let follow: BTreeSet<EdgeKind> = [EdgeKind::Related].into();
    let started = std::time::Instant::now();
    let graph = trace(&["t0".into()], &follow, 5000, &links);
    let elapsed = started.elapsed();
    assert_eq!(graph.nodes.len(), 1001);
    println!("a chain of 1,001 transactions traced in {elapsed:?}; a link seen twice led to the same transaction, not a new one");
}
