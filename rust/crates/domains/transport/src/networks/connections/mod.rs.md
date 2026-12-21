<!-- Src Networks Connections interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `connection_availability.rs`, `connection_constraints.rs`, `connection_direction.rs`, `network_connection.rs`. The pinned owner design declares `src/networks/connections/mod.rs` at line 741.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `connection_availability.rs`, `connection_constraints.rs`, `connection_direction.rs`, `network_connection.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `connection_availability.rs`, `connection_constraints.rs`, `connection_direction.rs`, `network_connection.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
facility and approved topology publishers
   ↓
Src Networks Connections interface composition
   ↓
route and transfer feasibility reader
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by network edition, node ID and edge ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for network revision, node/edge IDs and availability evidence. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Route and topology revisions. Use circular A→B→A with distinct A occurrence IDs, only directed edges and an approved initial route. Publish a new revision without B. An existing trip still refers to its original ordered stops; a planning query cannot manufacture reverse links or treat missing distance as zero. For this module, compare closure over `connection_availability.rs`, `connection_constraints.rs`, `connection_direction.rs`, `network_connection.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
