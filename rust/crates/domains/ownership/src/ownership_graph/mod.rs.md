<!-- Src Ownership Graph interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `circular_ownership.rs`, `cross_holdings.rs`, `direct_paths.rs`, `effective_interest.rs`, `graph_contract.rs`, `graph_snapshot.rs`, `graph_validation.rs`, `historical_graph.rs`, `incremental_projection.rs`, `indirect_paths.rs`, `multiple_paths.rs`, `ownership_edge.rs`, `ownership_node.rs`, `traversal.rs`. The pinned owner design declares `src/ownership_graph/mod.rs` at line 505.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `circular_ownership`, `cross_holdings`, `direct_paths`, `effective_interest`, `graph_contract`, `graph_snapshot`, `graph_validation`, `historical_graph`, `incremental_projection`, `indirect_paths`, `multiple_paths`, `ownership_edge`, `ownership_node`, `traversal`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Verify the declared composition of these previously qualified child contracts: `circular_ownership.rs`, `cross_holdings.rs`, `direct_paths.rs`, `effective_interest.rs`, `graph_contract.rs`, `graph_snapshot.rs`, `graph_validation.rs`, `historical_graph.rs`, `incremental_projection.rs`, `indirect_paths.rs`, `multiple_paths.rs`, `ownership_edge.rs`, `ownership_node.rs`, `traversal.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified scoped ownership edges
   ↓
Src Ownership Graph interface composition
   ↓
Graph and disclosure consumers
~~~

# Scalability

No semantic limit is imposed on eligible ownership graph records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned snapshot, approved edge priority and stable scoped node/edge ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound accidental traversal and retained state; return incomplete coverage or continuation instead of an invented complete graph.

# Errors

Use typed CycleUnsupported / IncompleteCoverage / BasisMismatch / ScopeDenied outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `node_ref`, `edge_ref`, `measure`, `fraction`, `scope`, `as_of`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Control, graph and incomplete evidence (NotRun). Entity A owns 1/2 of B and B owns 1/2 of C on one compatible complete economic path. The candidate economic interest through that path is exactly 1/4 under approved policy, not control. Add a circular or duplicated path without supporting policy: preserve original graph and return unresolved for affected aggregation; never silently exclude the path to produce a certain result. For this module, compare closure over `circular_ownership.rs`, `cross_holdings.rs`, `direct_paths.rs`, `effective_interest.rs`, `graph_contract.rs`, `graph_snapshot.rs`, `graph_validation.rs`, `historical_graph.rs`, `incremental_projection.rs`, `indirect_paths.rs`, `multiple_paths.rs`, `ownership_edge.rs`, `ownership_node.rs`, `traversal.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
