<!-- Src Inspections composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `inspection_record.rs`, `inspection_requirement.rs`, `inspection_result.rs`, `inspection_schedule.rs`, `inspection_template_reference.rs`. The pinned owner design declares `src/inspections/mod.rs` at line 1657.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `contexts`, `inspection_record.rs`, `inspection_requirement.rs`, `inspection_result.rs`, `inspection_schedule.rs`, `inspection_template_reference.rs`, `outcomes`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Preserve child authority for `inspection_record.rs`, `inspection_requirement.rs`, `inspection_result.rs`, `inspection_schedule.rs`, `inspection_template_reference.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
competent civilian inspectors and asset references
   ↓
Src Inspections composition contract
   ↓
transport readiness and audit
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by equipment, inspection scope and qualified edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for asset configuration, inspection ID, scope, validity and evidence status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Maintenance complete but not released.** Vehicle configuration V2 has a hold and work-complete record. V1 inspection and a V2 work receipt are insufficient to clear it. Independently qualified V2 release with correct restriction link removes only that hold. A separate open restriction keeps operational readiness false. Independently exercise the boundary with `inspection_record.rs`, `inspection_requirement.rs`, `inspection_result.rs`, `inspection_schedule.rs`, `inspection_template_reference.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
