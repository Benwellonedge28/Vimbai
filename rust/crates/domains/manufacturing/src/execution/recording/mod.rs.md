<!-- Recording module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns execution / recording module boundary for Manufacturing `execution/recording`. The pinned owner design declares `src/execution/recording/mod.rs` at line 1097.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `downtime.rs`, `labour_time.rs`, `machine_time.rs`, `material_consumption.rs`, `process_observation.rs`, `production_quantity.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Verify these unchanged named child design contracts: `downtime.rs`, `process_observation.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
qualified civilian operators and authority responses
   ↓
Recording module composition
   ↓
administrative work records and owner handoff
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by work sequence and committed event ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for operation, tool/resource/actor scope, revision and separately qualified receipts. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Restart after evidence commit. Capture a reviewed administrative work event, commit, then drop reply. Recover original ID, stable receipt and exact version; same ID changed quantity conflicts. Do not execute work, append duplicate events or recreate downstream stock/cost effects. Exercise `downtime.rs`, `process_observation.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
