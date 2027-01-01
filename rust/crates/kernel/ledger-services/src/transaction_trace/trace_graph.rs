//! The trace as a graph: nodes by their stable ids, links typed and directed, each node visited once, and where the budget ran out
//! said, so a loop or a long trace ends honestly.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EdgeKind {
    Posted,
    Corrected,
    Settled,
    Approved,
    SourcedFrom,
    Related,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub kind: EdgeKind,
    pub why: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceGraph {
    pub nodes: BTreeSet<String>,
    pub edges: Vec<Edge>,
    /// Nodes reached but not followed because the budget ran out.
    pub unexplored: Vec<String>,
}

pub fn trace(
    roots: &[String],
    follow: &BTreeSet<EdgeKind>,
    budget: usize,
    links: &[Edge],
) -> TraceGraph {
    let mut by_from: BTreeMap<&str, Vec<&Edge>> = BTreeMap::new();
    for edge in links.iter().filter(|edge| follow.contains(&edge.kind)) {
        by_from.entry(edge.from.as_str()).or_default().push(edge);
    }
    let mut graph = TraceGraph::default();
    let mut queue: VecDeque<String> = roots.iter().cloned().collect();
    while let Some(node) = queue.pop_front() {
        if graph.nodes.contains(&node) {
            continue;
        }
        if graph.nodes.len() >= budget {
            graph.unexplored.push(node);
            continue;
        }
        for edge in by_from.get(node.as_str()).into_iter().flatten() {
            graph.edges.push((*edge).clone());
            queue.push_back(edge.to.clone());
        }
        graph.nodes.insert(node);
    }
    graph.unexplored.sort();
    graph.unexplored.dedup();
    graph
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edge(from: &str, to: &str, kind: EdgeKind) -> Edge {
        Edge {
            from: from.into(),
            to: to.into(),
            kind,
            why: "recorded link".into(),
        }
    }

    #[test]
    fn a_loop_is_visited_once_and_a_short_budget_says_what_it_left() {
        let links = [
            edge("invoice", "entry", EdgeKind::Posted),
            edge("entry", "reversal", EdgeKind::Corrected),
            edge("reversal", "invoice", EdgeKind::Related),
        ];
        let every: BTreeSet<EdgeKind> =
            [EdgeKind::Posted, EdgeKind::Corrected, EdgeKind::Related].into();
        let whole = trace(&["invoice".into()], &every, 10, &links);
        assert_eq!(whole.nodes.len(), 3);
        assert!(whole.unexplored.is_empty());
        let short = trace(&["invoice".into()], &every, 1, &links);
        assert_eq!(short.unexplored, vec!["entry".to_owned()]);
    }

    #[test]
    fn links_of_a_kind_not_asked_for_are_not_followed() {
        let links = [
            edge("invoice", "entry", EdgeKind::Posted),
            edge("entry", "payment", EdgeKind::Settled),
        ];
        let graph = trace(&["invoice".into()], &[EdgeKind::Posted].into(), 10, &links);
        assert!(!graph.nodes.contains("payment"));
    }
}
