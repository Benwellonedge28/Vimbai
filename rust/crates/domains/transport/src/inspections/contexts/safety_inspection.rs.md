<!-- Safety Inspection evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns safety inspection for Transport `inspections/contexts`. The pinned owner design declares `src/inspections/contexts/safety_inspection.rs` at line 1671.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Capture competent authority and effective report references; no steps, limits or control modifications. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
competent civilian inspectors and asset references
   ↓
Safety Inspection evidence boundary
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

**Proposed; NotRun.** **Maintenance complete but not released.** Vehicle configuration V2 has a hold and work-complete record. V1 inspection and a V2 work receipt are insufficient to clear it. Independently qualified V2 release with correct restriction link removes only that hold. A separate open restriction keeps operational readiness false. At the safety inspection boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Compare the independent source result, not an inferred write.
