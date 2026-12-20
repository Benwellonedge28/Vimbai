<!-- Statistical Process Control module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns quality / statistical process control module boundary for Manufacturing `quality/statistical_process_control`. The pinned owner design declares `src/quality/statistical_process_control/mod.rs` at line 1285.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `capability_input.rs`, `control_chart_input.rs`, `exception_detection.rs`, `measurement_series.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Verify these unchanged named child design contracts: `exception_detection.rs`, `measurement_series.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
competent external civilian authorities and report references
   ↓
Statistical Process Control module composition
   ↓
quality and Inventory reconciliation readers
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by lot and authorized qualification revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for lot, opaque report, qualified disposition, validity and approved portion. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Completion independent of lot release. Record reviewed completion of ten ordinary units and independently qualified release of eight. Inventory accepts six; display ten complete, eight released, six in stock and applicable two still held. Missing quality data or external test report must not become released. Exercise `exception_detection.rs`, `measurement_series.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
