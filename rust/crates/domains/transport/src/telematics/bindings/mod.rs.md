<!-- Src Telematics Bindings composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `device_provider.rs`, `integration_binding.rs`, `sensor_provider.rs`, `streaming_binding.rs`. The pinned owner design declares `src/telematics/bindings/mod.rs` at line 1761.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `device_provider.rs`, `integration_binding.rs`, `sensor_provider.rs`, `streaming_binding.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Preserve child authority for `device_provider.rs`, `integration_binding.rs`, `sensor_provider.rs`, `streaming_binding.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
authorized read-only civilian sensor provider
   ↓
Src Telematics Bindings composition contract
   ↓
condition, usage and tracking projections
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, epoch and source sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for installation epoch, signal ID, observed/received time, units and quality. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Scope and delayed readings.** Deduplicate the same device sequence from the same installation epoch; reject different content on the same key. Preserve late approved history without rolling back most recent valid view. Hide precise location from unrelated Book; missing samples yield coverage gap, not zero or normal. Independently exercise the boundary with `device_provider.rs`, `integration_binding.rs`, `sensor_provider.rs`, `streaming_binding.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
